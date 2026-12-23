# Waits until fewer than three cargo builds run. One build is one cargo.exe that owns a rustc; test runs without a compiler are not counted.
busy() { powershell -NoProfile -Command "(Get-CimInstance Win32_Process -Filter \"Name='rustc.exe'\" | Select-Object -Expand ParentProcessId -Unique | Measure-Object).Count" | tr -d '\r '; }
until b=$(busy); [ "${b:-9}" -lt 3 ]; do sleep 20; done
