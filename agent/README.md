# Pack Guardian Local Agent

The local agent owns local policy state and exposes only the minimum integration surface needed by the desktop app and supported browser extension.

For Windows, enforcement should use documented OS/browser management interfaces and least privilege. It should not attempt to bypass another administrator's controls.

The agent is designed to continue enforcing the last known local policy when cloud services are unavailable.
