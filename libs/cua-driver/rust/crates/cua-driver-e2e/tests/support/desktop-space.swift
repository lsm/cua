// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Cua AI, Inc.

import Cocoa

@_silgen_name("CGSMainConnectionID") func connection() -> Int32
@_silgen_name("CGSCopyManagedDisplaySpaces")
func copyDisplays(_ connection: Int32) -> Unmanaged<CFArray>?
@_silgen_name("CoreDockSendNotification")
func sendDockNotification(_ name: CFString, _ flags: Int32) -> Int32

struct SetupError: Error { let reason: String; init(_ reason: String) { self.reason = reason } }

func display() throws -> (current: UInt64, spaces: [UInt64]) {
    guard let displays = copyDisplays(connection())?.takeRetainedValue() as? [[String: Any]],
          displays.count == 1, let display = displays.first,
          let current = display["Current Space"] as? [String: Any],
          let currentID = current["ManagedSpaceID"] as? UInt64,
          let spaces = display["Spaces"] as? [[String: Any]] else {
        throw SetupError("requires one display with readable Spaces")
    }
    return (currentID, spaces.compactMap { $0["ManagedSpaceID"] as? UInt64 })
}

func attribute<T>(_ element: AXUIElement, _ name: String) -> T? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else {
        return nil
    }
    return value as? T
}

func children(_ element: AXUIElement) -> [AXUIElement] { attribute(element, "AXChildren") ?? [] }

func child(_ element: AXUIElement, _ identifier: String) -> AXUIElement? {
    children(element).first { attribute($0, "AXIdentifier") == identifier }
}

func waitFor<T>(_ reason: String, _ read: () throws -> T?) throws -> T {
    let deadline = ProcessInfo.processInfo.systemUptime + 5
    repeat {
        if let value = try read() { return value }
        Thread.sleep(forTimeInterval: 0.05)
    } while ProcessInfo.processInfo.systemUptime < deadline
    throw SetupError(reason)
}

func toggleMissionControl() throws {
    let result = sendDockNotification("com.apple.expose.awake" as CFString, 0)
    guard result == 0 else { throw SetupError("Mission Control notification failed: \(result)") }
}

func perform(_ action: String, on element: AXUIElement) throws {
    let result = AXUIElementPerformAction(element, action as CFString)
    guard result == .success else { throw SetupError("\(action) failed: \(result.rawValue)") }
}

func inMissionControl(_ work: (AXUIElement) throws -> Void) throws {
    guard AXIsProcessTrusted() else { throw SetupError("fixture helper requires Accessibility") }
    guard let dock = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.dock").first else {
        throw SetupError("Dock missing")
    }
    let app = AXUIElementCreateApplication(dock.processIdentifier)
    guard child(app, "mc") == nil else { throw SetupError("Mission Control is already open") }
    try toggleMissionControl()
    defer { if child(app, "mc") != nil { try? toggleMissionControl() } }
    let spaces = try waitFor("Mission Control Spaces bar missing") {
        child(app, "mc").flatMap { child($0, "mc.display") }.flatMap { child($0, "mc.spaces") }
    }
    try work(spaces)
    try toggleMissionControl()
    _ = try waitFor("Mission Control did not close") { child(app, "mc") == nil ? true : nil }
}

func select(_ id: UInt64) throws {
    let layout = try display()
    guard let origin = layout.spaces.firstIndex(of: layout.current),
          let destination = layout.spaces.firstIndex(of: id) else { throw SetupError("unknown Space \(id)") }
    if origin == destination { return }
    let step = origin < destination ? 1 : -1
    let key: CGKeyCode = step == 1 ? 124 : 123
    guard let down = CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: true),
          let up = CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: false) else {
        throw SetupError("could not create the desktop-switch shortcut")
    }
    down.flags = .maskControl
    up.flags = .maskControl
    for index in stride(from: origin + step, through: destination, by: step) {
        down.post(tap: .cghidEventTap)
        up.post(tap: .cghidEventTap)
        let expected = layout.spaces[index]
        _ = try waitFor("Control-arrow did not switch to Space \(expected)") {
            try display().current == expected ? true : nil
        }
    }
}

func remove(_ id: UInt64) throws {
    let layout = try display()
    guard let index = layout.spaces.firstIndex(of: id) else { throw SetupError("unknown Space \(id)") }
    try inMissionControl { spaces in
        let item = try waitFor("Mission Control Spaces list does not match WindowServer") {
            let items = child(spaces, "mc.spaces.list").map(children) ?? []
            return items.count == layout.spaces.count ? items[index] : nil
        }
        try perform("AXRemoveDesktop", on: item)
    }
    _ = try waitFor("fixture desktop still exists") { try display().spaces.contains(id) ? nil : true }
}

do {
    switch Array(CommandLine.arguments.dropFirst()) {
    case ["current"]:
        print(try display().current)
    case ["create"]:
        let initial = try display()
        try inMissionControl { spaces in
            let add = try waitFor("Mission Control add desktop button missing") { child(spaces, "mc.spaces.add") }
            try perform("AXPress", on: add)
        }
        let added = try waitFor("new desktop did not appear") {
            try display().spaces.first { !initial.spaces.contains($0) }
        }
        do { try select(added) } catch {
            try? select(initial.current)
            try? remove(added)
            throw error
        }
        print("\(initial.current) \(added)")
    case let args where args.count == 3 && args[0] == "restore":
        guard let initial = UInt64(args[1]), let added = UInt64(args[2]) else {
            throw SetupError("invalid restore Space IDs")
        }
        try select(initial)
        try remove(added)
    default:
        throw SetupError("expected create or restore <initial> <added>")
    }
} catch {
    fputs("desktop Space setup: \(error)\n", stderr)
    exit(1)
}
