use sha2::{Digest, Sha256};
use starr_core::msg;
use starr_core::{
    control::{self, Client, Command, TRANSFER_CHUNK, TransferKind},
    profiles::STORE_LIMIT,
};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

pub enum Mode {
    Import,
    Export { profile_id: String, draft: bool },
}

pub fn file(path: &Path, mode: Mode, session: u64, revision: u64) -> Result<(), String> {
    let (begin, mut bytes, import) = match mode {
        Mode::Import => {
            let mut bytes = Vec::new();
            File::open(path)
                .and_then(|file| file.take((STORE_LIMIT + 1) as u64).read_to_end(&mut bytes))
                .map_err(|e| e.to_string())?;
            if !(1..=STORE_LIMIT).contains(&bytes.len()) {
                return Err(msg::FILE_SIZE.get().into());
            }
            (
                TransferKind::Import {
                    size: bytes.len(),
                    sha256: hash(&bytes),
                },
                bytes,
                true,
            )
        }
        Mode::Export { profile_id, draft } => (
            TransferKind::Export { profile_id, draft },
            Vec::new(),
            false,
        ),
    };
    let mut client = Client::connect().map_err(|e| e.to_string())?;
    let transfer = client
        .request(Command::BeginTransfer {
            session,
            revision,
            transfer: begin,
        })
        .map_err(|e| e.message)?;
    let id = transfer["transfer_id"]
        .as_u64()
        .ok_or(msg::NO_TRANSFER_ID.get())?;
    let result = (|| {
        let size = transfer["size"]
            .as_u64()
            .filter(|n| (1..=STORE_LIMIT as u64).contains(n))
            .ok_or(msg::BAD_RESPONSE_SIZE.get())? as usize;
        let expected = transfer["sha256"].as_str().ok_or(msg::NO_HASH.get())?;
        if import && (bytes.len() != size || hash(&bytes) != expected) {
            return Err(msg::WRONG_FILE.get().into());
        }
        for index in 0..size.div_ceil(TRANSFER_CHUNK) {
            let offset = index * TRANSFER_CHUNK;
            let end = (offset + TRANSFER_CHUNK).min(size);
            let data = import.then(|| control::encode_chunk(&bytes[offset..end]));
            let response = client
                .request(Command::TransferChunk {
                    transfer_id: id,
                    index,
                    data,
                })
                .map_err(|e| e.message)?;
            if response["index"].as_u64() != Some(index as u64) {
                return Err(msg::CHUNK_ORDER.get().into());
            }
            if !import {
                let part = response["data"].as_str().ok_or(msg::MISSING_CHUNK.get())?;
                bytes.extend(control::decode_chunk(part, end - offset).map_err(|e| e.message)?);
            }
        }
        if !import && hash(&bytes) != expected {
            return Err(msg::TRANSFER_CORRUPTED.get().into());
        }
        client
            .request(Command::FinishTransfer { transfer_id: id })
            .map_err(|e| e.message)?;
        if !import {
            let parent = path.parent().ok_or(msg::BAD_PATH.get())?;
            let mut temporary =
                tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
            temporary
                .write_all(&bytes)
                .and_then(|_| temporary.as_file().sync_all())
                .map_err(|e| e.to_string())?;
            temporary.persist(path).map_err(|e| e.to_string())?;
            File::open(parent)
                .and_then(|dir| dir.sync_all())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = client.request(Command::CancelTransfer { transfer_id: id });
    }
    result
}

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
