# launch_app in a build-bound private worker

Run this on macOS with a logged-in desktop at the candidate commit:

```bash
libs/cua-driver/tests/runners/macos/inherited-stream.sh
```

It builds a driver bound to a signed fixture host, then asks the worker over the
inherited stream to launch a new Calculator instance. The reply must carry the
new pid, and the runner ends that instance. The same run must refuse the launch
helper argument from any parent other than the driver, and refuse it alongside
other arguments.
