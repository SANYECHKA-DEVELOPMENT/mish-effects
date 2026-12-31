// SPDX-License-Identifier: GPL-3.0-only
//! Is a package of a release ours? A release has a list of the checksums of its files, and that
//! list is signed with a key of the project. The program carries the public half. It installs
//! nothing whose checksum is not in a list that was signed so.
//!
//! Only arithmetic here: what is asked of the network and done to the disk is elsewhere.

use aws_lc_rs::digest::{Context, SHA256};
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use semver::Version;

/// The list of checksums of a release, and its signature.
pub const SUMS: &str = "SHA256SUMS.txt";
pub const SIGNATURE: &str = "SHA256SUMS.txt.sig";

/// The public halves of the keys that sign the lists. There may be two for a while, when one is
/// replaced: a version that knows only the old one has to be led to one that knows both.
/// The secret half signs in the workflow that makes a release (`scripts/release-draft.sh`).
pub const KEYS: [[u8; 32]; 1] = [[
    0x33, 0xd2, 0x67, 0x5b, 0xc7, 0x95, 0xc8, 0x4c, 0x58, 0xeb, 0x86, 0x24, 0xe0, 0x11, 0x5e, 0x89,
    0xce, 0x25, 0x7a, 0x78, 0x44, 0x27, 0xd4, 0x50, 0xae, 0x03, 0x95, 0x24, 0x9b, 0xc2, 0x75, 0x5c,
]];

/// How this copy of the program came to the computer: it says which file of a release is its
/// update, and how that one is put in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Package {
    /// A disk image with the application, for the processors of Apple or of Intel.
    Mac {
        intel: bool,
    },
    /// The installer.
    Windows,
    Deb,
    Rpm,
    /// The archive, unpacked wherever its owner wanted.
    Tar,
}

impl Package {
    /// The name of its file in the release of a version.
    pub fn file(self, version: &Version) -> String {
        match self {
            Package::Mac { intel: false } => format!("MISH-Effects-{version}-macos-arm64.dmg"),
            Package::Mac { intel: true } => format!("MISH-Effects-{version}-macos-x86_64.dmg"),
            Package::Windows => format!("MISH-Effects-{version}-windows-x86_64-setup.exe"),
            Package::Deb => format!("mish-effects-{version}-linux-x86_64.deb"),
            Package::Rpm => format!("mish-effects-{version}-linux-x86_64.rpm"),
            Package::Tar => format!("mish-effects-{version}-linux-x86_64.tar.gz"),
        }
    }
}

/// Why a list or a file is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The signature is not one of 64 bytes written as 128 hexadecimal digits.
    NoSignature,
    /// No key of the project made this signature of this list.
    NotOurs,
    /// The list is ours, but the file is not in it, or is there twice.
    NotListed,
    /// The file is not the one the list speaks of.
    Changed,
}

fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.as_bytes();
    if text.len() != 2 * N {
        return None;
    }
    let digit = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let mut out = [0u8; N];
    for (i, pair) in text.chunks_exact(2).enumerate() {
        out[i] = digit(pair[0])? << 4 | digit(pair[1])?;
    }
    Some(out)
}

/// The checksum of the file `name` in a list, if one of `keys` signed the list as it is, byte for
/// byte. The signature is checked before a line of the list is read.
pub fn listed(
    keys: &[[u8; 32]],
    sums: &[u8],
    signature: &str,
    name: &str,
) -> Result<[u8; 32], Refused> {
    let signature: [u8; 64] = unhex(signature.trim()).ok_or(Refused::NoSignature)?;
    let signed = |key: &[u8; 32]| {
        UnparsedPublicKey::new(&ED25519, key)
            .verify(sums, &signature)
            .is_ok()
    };
    if !keys.iter().any(signed) {
        return Err(Refused::NotOurs);
    }
    // As `sha256sum` writes it: the checksum, two spaces or a space and a star, the name.
    let text = std::str::from_utf8(sums).map_err(|_| Refused::NotListed)?;
    let of = |line: &str| {
        let (sum, rest) = line.split_once(' ')?;
        let file = rest.strip_prefix(' ').or_else(|| rest.strip_prefix('*'))?;
        (file == name).then(|| unhex::<32>(sum)).flatten()
    };
    let mut found = text.lines().filter_map(of);
    match (found.next(), found.next()) {
        (Some(sum), None) => Ok(sum),
        _ => Err(Refused::NotListed),
    }
}

/// The checksum of what is read, piece by piece: a package is too large to be held whole.
pub struct Sum(Context);

impl Default for Sum {
    fn default() -> Sum {
        Sum(Context::new(&SHA256))
    }
}

impl Sum {
    pub fn add(&mut self, piece: &[u8]) {
        self.0.update(piece);
    }

    /// Is this the file that the list speaks of?
    pub fn is(self, listed: &[u8; 32]) -> Result<(), Refused> {
        if self.0.finish().as_ref() == listed {
            Ok(())
        } else {
            Err(Refused::Changed)
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};

    /// A key of a test, by its number, and the public half.
    pub(crate) fn key(n: u8) -> (Ed25519KeyPair, [u8; 32]) {
        let pair = Ed25519KeyPair::from_seed_unchecked(&[n; 32]).expect("a key");
        let public = pair.public_key().as_ref().try_into().expect("32 bytes");
        (pair, public)
    }

    pub(crate) fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    pub(crate) fn sum_of(bytes: &[u8]) -> [u8; 32] {
        let mut c = Context::new(&SHA256);
        c.update(bytes);
        c.finish().as_ref().try_into().expect("32 bytes")
    }

    /// A list as a release has it, for these files, signed with a key.
    pub(crate) fn list(files: &[(&str, &[u8])], pair: &Ed25519KeyPair) -> (Vec<u8>, String) {
        let lines = files
            .iter()
            .map(|(name, bytes)| format!("{}  {name}\n", hex(&sum_of(bytes))));
        let sums: String = lines.collect();
        let signature = hex(pair.sign(sums.as_bytes()).as_ref());
        (sums.into_bytes(), signature)
    }

    #[test]
    fn every_package_has_the_name_it_has_in_a_release() {
        let v = Version::new(0, 1, 0);
        // The names of 0.1.0, as they stand on its page.
        let all = [
            (
                Package::Mac { intel: false },
                "MISH-Effects-0.1.0-macos-arm64.dmg",
            ),
            (
                Package::Mac { intel: true },
                "MISH-Effects-0.1.0-macos-x86_64.dmg",
            ),
            (
                Package::Windows,
                "MISH-Effects-0.1.0-windows-x86_64-setup.exe",
            ),
            (Package::Deb, "mish-effects-0.1.0-linux-x86_64.deb"),
            (Package::Rpm, "mish-effects-0.1.0-linux-x86_64.rpm"),
            (Package::Tar, "mish-effects-0.1.0-linux-x86_64.tar.gz"),
        ];
        for (package, name) in all {
            assert_eq!(package.file(&v), name);
        }
    }

    #[test]
    fn a_file_is_taken_only_from_a_list_that_a_key_of_ours_signed() {
        let ((pair, ours), (other, theirs)) = (key(1), key(2));
        let dmg: &[u8] = b"the application";
        let (sums, signature) = list(&[("a.dmg", dmg), ("b.exe", b"the installer")], &pair);
        let sum = listed(&[theirs, ours], &sums, &format!("{signature}\n"), "a.dmg");
        assert_eq!(sum, Ok(sum_of(dmg)));

        // Another key, a key that is not among ours, and no key at all.
        let (_, forged) = list(&[("a.dmg", dmg)], &other);
        assert_eq!(
            listed(&[ours], &sums, &forged, "a.dmg"),
            Err(Refused::NotOurs)
        );
        assert_eq!(
            listed(&[theirs], &sums, &signature, "a.dmg"),
            Err(Refused::NotOurs)
        );
        assert_eq!(
            listed(&[], &sums, &signature, "a.dmg"),
            Err(Refused::NotOurs)
        );
        // A list changed after it was signed, by one letter.
        let mut changed = sums.clone();
        changed[70] ^= 1;
        assert_eq!(
            listed(&[ours], &changed, &signature, "a.dmg"),
            Err(Refused::NotOurs)
        );
        // What is no signature.
        for bad in ["", "zz", &signature[2..], &format!("{signature}00")] {
            assert_eq!(
                listed(&[ours], &sums, bad, "a.dmg"),
                Err(Refused::NoSignature)
            );
        }
    }

    /// A list signed with OpenSSL, as the workflow of a release signs it:
    /// `openssl pkeyutl -sign -rawin`, and the 64 bytes written as hexadecimal digits.
    #[test]
    fn a_signature_made_by_openssl_is_taken() {
        let key = [
            0x92, 0x2f, 0x6d, 0x2e, 0x49, 0xd2, 0x9a, 0x82, 0x51, 0x8a, 0xa1, 0x5b, 0xb4, 0xa1,
            0x05, 0x90, 0x09, 0x9a, 0xd6, 0x3f, 0x06, 0xd0, 0x20, 0xcf, 0x8e, 0x1f, 0xe9, 0xd7,
            0xca, 0x94, 0x21, 0x55,
        ];
        let sums = "59b33147eed775afbd220ad5c1d10dfd17c401cb664c3c05a2e877c208d45bfb  MISH-Effects-9.9.9-macos-arm64.dmg\n\
                    c8d18c54d108f4f0237eb4e1c4473cfd3dbd267afe97c2d967003bda0f546e08  mish-effects-9.9.9-linux-x86_64.tar.gz\n";
        let signature = "c339a028d9d2af348e4aa62a388e9ca81227ac8c54b8c4476a210f0907c384a4\
                         fc34e08f7d452afcb27be43c1df28502870a712929317d2e0116b1da312b3d07";
        let name = Package::Mac { intel: false }.file(&Version::new(9, 9, 9));
        let sum = listed(&[key], sums.as_bytes(), signature, &name);
        assert_eq!(sum, Ok(sum_of(b"the application")));
        // The key of the project did not sign this one.
        assert_eq!(
            listed(&KEYS, sums.as_bytes(), signature, &name),
            Err(Refused::NotOurs)
        );
    }

    #[test]
    fn only_a_file_that_is_listed_once_by_its_whole_name_is_taken() {
        let (pair, ours) = key(3);
        let sign = |text: &str| {
            (
                text.as_bytes().to_vec(),
                hex(pair.sign(text.as_bytes()).as_ref()),
            )
        };
        let sum = hex(&[7; 32]);
        let (sums, signature) = sign(&format!(
            "{sum}  a.dmg\n{sum} *b.exe\n{sum}  c\n{sum}  c\nshort  d\n{sum} e\n"
        ));
        let of = |name: &str| listed(&[ours], &sums, &signature, name);
        assert_eq!(of("a.dmg"), Ok([7; 32]));
        assert_eq!(of("b.exe"), Ok([7; 32]));
        // A part of a name, a name that is there twice, a checksum that is none, one space.
        for name in ["a", ".dmg", "a.dmg ", "c", "d", "e", ""] {
            assert_eq!(of(name), Err(Refused::NotListed), "{name:?}");
        }
    }

    #[test]
    fn a_file_that_was_changed_is_told_from_the_one_listed() {
        let whole: Vec<u8> = (0..200_000u32).map(|i| (i * 31 % 251) as u8).collect();
        let listed = sum_of(&whole);
        let mut sum = Sum::default();
        whole.chunks(7919).for_each(|piece| sum.add(piece));
        assert_eq!(sum.is(&listed), Ok(()));
        let mut sum = Sum::default();
        sum.add(&whole[..whole.len() - 1]);
        assert_eq!(sum.is(&listed), Err(Refused::Changed));
    }
}
