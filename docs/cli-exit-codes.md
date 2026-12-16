# `tm-app` exit codes

Stable contract; scripts may branch on these values.

| Code | Name | Meaning |
|---:|---|---|
| 0 | Ok | Command completed. |
| 1 | Internal | Unexpected I/O or unimplemented path. |
| 2 | Usage | Reserved for clap argument/usage errors (clap default). |
| 3 | ConfigInvalid | Settings/registry file cannot be parsed, or its values are invalid. |
| 4 | SchemaUnsupported | File schema version is newer than this build supports. |
| 5 | PlatformUnsupported | OS/platform fact could not be determined. |
| 6 | DoctorUnhealthy | `doctor` found at least one failed check. |
| 7 | NotFound | The app id or record named in the command does not exist. |

Source of truth: `TmError::code()` and `ErrorCode` in `crates/tm-domain/src/error.rs`.
`tm-app doctor --json` still prints a full report and exits `6` when unhealthy, so a script can read both.
