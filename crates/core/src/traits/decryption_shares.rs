// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The capability for decryption shares, in the one scheme the adapter says it
// verifies (§4): whether a member's decryption share of a ciphertext verifies
// under its key. padrino never decrypts and never combines them.
pub trait DecryptionShares {
    fn scheme(&self) -> u64;
    fn verifies(&self, key: &[u8], ciphertext: &[u8], share: &[u8]) -> bool;
}
