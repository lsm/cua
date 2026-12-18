// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Cua AI, Inc.

//! Immediate, target-local readback for an advertised native button press.

use super::{children_of, parent_of, role_of, MAX_ANCESTRY_DEPTH};
use crate::ax::bindings::{
    ax_get_window_id, copy_bool_attr, copy_string_attr, kAXErrorSuccess, AXUIElementRef,
    AXUIElementSetMessagingTimeout,
};
use crate::ax::snapshot::RetainedElement;
use core_foundation::base::{CFEqual, CFTypeRef};
use std::time::{Duration, Instant};

const BUDGET: Duration = Duration::from_millis(150);

fn same_element(a: &RetainedElement, b: &RetainedElement) -> bool {
    unsafe { CFEqual(a.as_ptr() as CFTypeRef, b.as_ptr() as CFTypeRef) != 0 }
}

struct Read(Instant);

impl Read {
    fn with_button<T>(
        button: &RetainedElement,
        budget: Duration,
        f: impl FnOnce(&Self) -> Option<T>,
    ) -> Option<T> {
        let read = Self(Instant::now() + budget);
        let result = f(&read);
        unsafe {
            AXUIElementSetMessagingTimeout(
                button.as_ptr() as AXUIElementRef,
                crate::ax::tree::AX_MESSAGING_TIMEOUT_SECONDS,
            );
        }
        result.filter(|_| Instant::now() < read.0)
    }

    fn bound(&self, element: &RetainedElement) -> Option<AXUIElementRef> {
        let left = self.0.checked_duration_since(Instant::now())?;
        let ptr = element.as_ptr() as AXUIElementRef;
        (!left.is_zero()
            && unsafe { AXUIElementSetMessagingTimeout(ptr, left.as_secs_f32()) }
                == kAXErrorSuccess)
            .then_some(ptr)
    }

    fn ancestry(
        &self,
        button: &RetainedElement,
    ) -> Option<(RetainedElement, Option<RetainedElement>)> {
        let mut current = button.clone();
        let mut sheet = None;
        for _ in 0..MAX_ANCESTRY_DEPTH {
            self.bound(&current)?;
            current = parent_of(&current)?;
            self.bound(&current)?;
            match role_of(&current)?.as_str() {
                "AXWindow" => return Some((current, sheet)),
                "AXWebArea" | "AXApplication" => return None,
                "AXSheet" if sheet.is_some() => return None,
                "AXSheet" => sheet = Some(current.clone()),
                _ => {}
            }
        }
        None
    }

    // An unreadable or ambiguous child list never proves a dismissal.
    fn sheet(&self, window: &RetainedElement, id: u32) -> Option<Option<RetainedElement>> {
        if unsafe { ax_get_window_id(self.bound(window)?) } != Some(id) {
            return None;
        }
        self.bound(window)?;
        // A failed AX slice also returns zero children. Request one extra
        // so that a truncated list cannot pass as the complete window.
        const LIMIT: usize = 64;
        let children = children_of(window, LIMIT + 1);
        if children.is_empty() || children.len() > LIMIT {
            return None;
        }
        let mut sheet = None;
        for child in children {
            self.bound(&child)?;
            if role_of(&child)? == "AXSheet" && sheet.replace(child).is_some() {
                return None;
            }
        }
        Some(sheet)
    }

    fn state(&self, button: &RetainedElement) -> Option<(String, bool)> {
        self.bound(button)?;
        if role_of(button)? != "AXButton" {
            return None;
        }
        let title = unsafe { copy_string_attr(self.bound(button)?, "AXTitle") }?;
        let enabled = unsafe { copy_bool_attr(self.bound(button)?, "AXEnabled") }?;
        (!title.trim().is_empty()).then_some((title, enabled))
    }
}

pub(crate) struct Probe {
    button: RetainedElement,
    window: RetainedElement,
    id: u32,
    title: String,
    enclosing_sheet: Option<RetainedElement>,
    sheet_addressed: bool,
}

impl Probe {
    /// # Safety
    /// The caller holds a live AX element through dispatch.
    pub(crate) unsafe fn before(element: AXUIElementRef, id: u32, title: &str) -> Option<Self> {
        let button = RetainedElement::retain(element as usize);
        Read::with_button(&button, BUDGET, |read| {
            let (window, ancestor) = read.ancestry(&button)?;
            let root = ax_get_window_id(read.bound(&window)?)?;
            // Only the button's own sheet can authorize a non-parent address.
            if id != root && ax_get_window_id(read.bound(ancestor.as_ref()?)?) != Some(id) {
                return None;
            }
            let enclosing_sheet = match (ancestor, read.sheet(&window, root)?) {
                (None, None) => None,
                (Some(parent), Some(sheet)) if same_element(&parent, &sheet) => Some(sheet),
                _ => return None,
            };
            let (live, enabled) = read.state(&button)?;
            (enabled && live == title).then(|| Self {
                button: button.clone(),
                window,
                id: root,
                title: live,
                enclosing_sheet,
                sheet_addressed: id != root,
            })
        })
    }

    fn effect(&self, read: &Read, settling: bool) -> Option<Effect> {
        let mut sheet = read.sheet(&self.window, self.id)?;
        if let Some(original) = &self.enclosing_sheet {
            // AppKit can leave the same sheet attached during its closing animation.
            while let Some(current) = sheet {
                if !settling || !same_element(original, &current) {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
                sheet = read.sheet(&self.window, self.id)?;
            }
            return Some(Effect::Closed);
        }
        let (window, ancestor) = read.ancestry(&self.button)?;
        if !same_element(&window, &self.window) || ancestor.is_some() {
            return None;
        }
        let (title, enabled) = read.state(&self.button)?;
        match sheet {
            Some(sheet) if title == self.title => Some(Effect::Opened(sheet)),
            None if !enabled && title.trim() != self.title.trim() => Some(Effect::Disabled(title)),
            _ => None,
        }
    }

    pub(crate) fn confirmed_effect(self) -> Option<&'static str> {
        let budget = if self.sheet_addressed {
            Duration::from_millis(500)
        } else {
            BUDGET
        };
        Read::with_button(&self.button, budget, |read| {
            let first = self.effect(read, self.sheet_addressed)?;
            std::thread::sleep(Duration::from_millis(25));
            let second = self.effect(read, false)?;
            match (first, second) {
                (Effect::Closed, Effect::Closed) => Some(" Its sheet closed."),
                (Effect::Opened(a), Effect::Opened(b)) if same_element(&a, &b) => {
                    Some(" Its window opened a sheet.")
                }
                (Effect::Disabled(a), Effect::Disabled(b)) if a == b => {
                    Some(" The button changed title and became disabled.")
                }
                _ => None,
            }
        })
    }
}

enum Effect {
    Opened(RetainedElement),
    Closed,
    Disabled(String),
}
