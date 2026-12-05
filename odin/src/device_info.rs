// Copyright 2026 John "topjohnwu" Wu
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::{OdinError, UsbBackendOption, UsbTransfer, create_backend};
use std::time::{Duration, Instant};

/// Identity fields reported by the bootloader's pre-handshake DVIF query.
#[derive(Debug, Default)]
pub struct DownloadIdentity {
    /// Device model, for example `SM-F968B`.
    pub model: Option<String>,
    /// Sales code reported by the device, for example `TUR`.
    pub sales_code: Option<String>,
    /// Installed bootloader build, for example `F968BXXS7BZH3`.
    pub bootloader_version: Option<String>,
}

/// Reads identity from one Download Mode device without starting an Odin session.
pub fn query_download_identity(backend: UsbBackendOption) -> Result<DownloadIdentity, OdinError> {
    let mut transport = create_backend(backend, false, false)?;
    read_identity(transport.as_mut())
}

fn read_identity(transport: &mut dyn UsbTransfer) -> Result<DownloadIdentity, OdinError> {
    if !transport.send_data(b"DVIF", 1000, false) {
        return Err(OdinError::SendPacketFailed);
    }

    // USB can deliver the whole record in one packet, while VCOM can split it
    // anywhere. A quiet interval delimits records on devices with no terminator.
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut data = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let limit = if data.is_empty() { 1000 } else { 150 };
        let timeout = (remaining.as_millis() as i32).clamp(1, limit);
        let count = transport.receive_data(&mut chunk, timeout, false);
        if count <= 0 {
            break;
        }
        if count as usize > chunk.len() || data.len() + count as usize > 4096 {
            return Err(OdinError::DeviceInfoUnavailable);
        }
        data.extend_from_slice(&chunk[..count as usize]);
    }

    let text = std::str::from_utf8(&data).map_err(|_| OdinError::DeviceInfoUnavailable)?;
    let payload = text.split_once("@#").map_or(text, |(_, fields)| fields);
    let mut identity = DownloadIdentity::default();
    // A timeout in the middle of a field must not autofill a partial model or CSC.
    // Samsung terminates fields with ';', sometimes followed by NUL padding.
    for field in payload.split_inclusive([';', '\0', '\r', '\n']) {
        let Some(field) = field.strip_suffix([';', '\0', '\r', '\n']) else {
            continue;
        };
        let Some((key, value)) = field.split_once('=') else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
            continue;
        }
        match key.trim() {
            "MODEL" => identity.model = Some(value.to_owned()),
            "SALES" => identity.sales_code = Some(value.to_owned()),
            "VER" => identity.bootloader_version = Some(value.to_owned()),
            _ => {}
        }
    }
    if identity.model.is_none()
        && identity.sales_code.is_none()
        && identity.bootloader_version.is_none()
    {
        return Err(OdinError::DeviceInfoUnavailable);
    }
    Ok(identity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OdinManager;
    use std::collections::VecDeque;

    struct FragmentedTransport {
        command: &'static [u8],
        reads: VecDeque<&'static [u8]>,
    }

    impl UsbTransfer for FragmentedTransport {
        fn reset(&mut self) {
            assert_eq!(self.command, b"ODIN", "DVIF must not reset the device");
        }

        fn send_data(&mut self, data: &[u8], _: i32, _: bool) -> bool {
            assert_eq!(data, self.command);
            true
        }

        fn receive_data(&mut self, data: &mut [u8], timeout: i32, _: bool) -> i32 {
            assert!((1..=1000).contains(&timeout));
            let bytes = self.reads.pop_front().unwrap_or_default();
            data[..bytes.len()].copy_from_slice(bytes);
            bytes.len() as i32
        }
    }

    #[test]
    fn diagnostic_query_joins_serial_fragments_and_ignores_truncated_values() {
        let mut transport = FragmentedTransport {
            command: b"DVIF",
            reads: VecDeque::from_iter([
                b"@#MOD".as_slice(),
                b"EL=SM-F968B;UN=X;SA",
                b"LES=TUR;VER=unfinished",
            ]),
        };
        let identity = read_identity(&mut transport).unwrap();
        assert_eq!(identity.model.as_deref(), Some("SM-F968B"));
        assert_eq!(identity.sales_code.as_deref(), Some("TUR"));
        assert!(identity.bootloader_version.is_none());
        assert_eq!(
            query_download_identity(UsbBackendOption::Mock)
                .unwrap()
                .bootloader_version
                .as_deref(),
            Some("F968BXXS7BZH3")
        );
    }

    #[test]
    fn unsupported_query_and_stale_failure_before_handshake() {
        let mut unsupported = FragmentedTransport {
            command: b"DVIF",
            reads: VecDeque::from([b"FAILunknown command".as_slice()]),
        };
        assert!(matches!(
            read_identity(&mut unsupported),
            Err(OdinError::DeviceInfoUnavailable)
        ));
        for reads in [
            vec![b"FAILunknown commandLOKE".as_slice()],
            vec![b"FA".as_slice(), b"ILunknown command", b"LO", b"KE"],
        ] {
            let transport = FragmentedTransport {
                command: b"ODIN",
                reads: reads.into(),
            };
            OdinManager::new(Box::new(transport), false).init().unwrap();
        }
        let transport = FragmentedTransport {
            command: b"ODIN",
            reads: VecDeque::from([b"FAILunknown command".as_slice()]),
        };
        assert!(matches!(
            OdinManager::new(Box::new(transport), false).init(),
            Err(OdinError::HandshakeMismatch { .. })
        ));
    }
}
