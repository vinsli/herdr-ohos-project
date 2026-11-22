# herdr-ohos-project

This repository is the project control plane for the HarmonyOS ports.

- `herdr-core-ohos` contains the OpenHarmony `herdr-core` fork and its `ohos-port` branch.
- `herdr-app` contains the `herdr-app` fork and its `ohos-port` branch.
- `gpui-ohos` contains the OpenHarmony GPUI platform backend and its `example/` HAP project (read-only reference; the port does not fork it).
- `backlog/` contains the migration tasks, architecture notes, device validation records, and upstream synchronization guidance.
- `scripts/` contains reproducible device build/install commands produced by the migration tasks.

Toolchain on this machine: DevEco Studio at `/Applications/DevEco-Studio.app` (SDK under `Contents/sdk/default/openharmony`, `hdc` under `.../toolchains/hdc`), device `45N0225614000270` (`2in1`, API 26).

The HarmonyOS client remains a remote client. Terminal processes and PTY ownership stay in the remote `herdr-core` host. The project does not introduce `pyt` or local PTY/fork/exec/child-process dependencies.
