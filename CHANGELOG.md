# Changelog

## 2.0.6

- After you read a phone in Download Mode, Firmware Explorer marks matching
  builds with **Bootloader match**. It checks the PDA and bootloader fields
  against the version the phone reported.
- Verify shows bytes hashed for each `.tar.md5` package. Each file gets its
  own pass or fail result as soon as it finishes. The CLI's `verify-md5`
  command also shows progress.
- Package verification handles Windows and Unix line endings and checksum
  footers without a final newline, both inside firmware ZIPs and in Verify.

## 2.0.5

- Firmware Explorer now reads the model, sales code, and available bootloader
  version directly from a phone in Samsung Download Mode using DVIF. A complete
  model and sales code start a firmware search. Manual entry is available for
  phones that omit these fields or do not support the query.

## 2.0.4

- Open or drop a firmware ZIP in Firmware Explorer to see its packages with
  HOME_CSC selected. You can review the flash before connecting the phone.
- Downloads start after preflight. Replacing a file and starting a flash each
  have a single confirmation. Navigation stays available during a transfer.
- Search firmware history without opening a download session. Older models
  using Samsung's `.enc2` format can now download and decrypt their firmware.
  Download speed and ETA follow the recent transfer rate and reset on resume.
- Report bootloader rejections during flashing, accept the alternate PIT upload
  acknowledgement, and handle the Galaxy S10 reboot sequence. Modem transfers
  use the negotiated protocol layout and LZ4 transfers report their expanded size.

## 2.0.3

This release adds firmware flashing straight from the downloaded ZIP without
requiring manual extraction.

- Flash firmware directly from the downloaded ZIP (CLI:
  samloader flash --zip; GUI: "Firmware ZIP" flash mode + "Flash this
  firmware" after download). Stored packages are read in place; compressed
  packages are unpacked into a managed temporary directory after a free-space
  check and are cleaned up when the operation finishes.
- Speeds up flash preflight by seeking past archive payloads instead of
  reading them, and fails closed on ZIP members or tar entries whose declared
  byte ranges extend past their container.
- Defaults the post-download flash handoff to HOME_CSC (keep data) and
  surfaces firmware package validation at review time in the desktop app.
- Routes desktop styling through the design-token system, adds a consistent
  keyboard focus ring, and fixes a light-theme shadow.

## 2.0.2

This release hardens samloader for public desktop distribution.

- Adds an all-known-build firmware explorer (stable, previous, and beta), CSC
  suggestions with custom-code support, connected-device model/CSC autofill,
  smarter download preflight and controls, and a reorganized UI that keeps the
  equivalent PowerShell CLI command visible and copyable.
- Fails closed for ambiguous devices, incompatible firmware entries, duplicate
  partitions, and incomplete repartition requests.
- Protects active downloads and flashes from conflicting operations, duplicate
  app instances, and accidental window closure.
- Uses authenticated firmware transport, verifies completed firmware archives,
  and installs downloads atomically through exclusive staging files.
- Makes device waiting cancellable in the desktop workflow and fixes the CLI
  wait behavior.
- Adds destructive CSC warnings, PowerShell-safe CLI command copying, resilient
  preferences, stale-state cleanup, and accessibility improvements.
- Adds debug and release test gates, dependency audits, signed Windows release
  automation, checksums, security policy, and third-party notices.
