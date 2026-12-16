Try BAASH and experimental BAASH Script in your terminal. Each BAASH package contains its commit ID in `REVISION`. The shell banner can be shared by multiple preview builds.

| Platform | Download |
| --- | --- |
| Windows x64, no WSL required | `baash-windows-x64.zip` |
| macOS, Apple silicon | `baash-macos-arm64.tar.gz` |
| macOS, Intel | `baash-macos-x86_64.tar.gz` |
| Linux or WSL x86_64, Ubuntu 24.04 or compatible | `baash-linux-x86_64.tar.gz` |

This preview includes Ridge, Bash completion on the first Tab and a picker on repeat Tab. The terminal ram uses the website portrait. On Windows, the bundled OpenSSH client and BAASH now share the same default home directory. Use forward slashes for paths inside Bash.

**Windows limitation.** On first launch, the bundled account lookup can misread accented characters in a profile path. If SSH reports an unexpected directory, use Windows OpenSSH from PowerShell. See the [Windows path guide](https://github.com/1801-DevTeam/baash/blob/main/docs/WINDOWS.md#paths-in-the-windows-shell).

Compare the download with `SHA256SUMS`. Extract into a fresh folder and keep the previous one for rollback. On Windows run the top-level `BAASH\baash.exe`. On Linux and Mac run `./baash` in the extracted folder. Type `exit` to return.

**Preview software.** Windows builds are unsigned. The Mac executables carry ad hoc signatures and are not notarized. Keep platform protections enabled. If a binary is blocked, use the [source build instructions](https://baashell.com/docs/build/).

[Installation and updates](https://baashell.com/download/) · [First five minutes](https://baashell.com/docs/getting-started/)

The matching source is `baash-source.tar.gz`, including locked Rust dependencies, license notices and build scripts. The Windows runtime also uses `baash-windows-msys2-sources.zip`. GitHub’s automatically generated source archives omit these bundled dependencies.
