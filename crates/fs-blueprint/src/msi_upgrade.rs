//! Pattern: Adapter (the `replaces` of the manifest, as `Obsolete` of the package, to the rows of the Upgrade table of an MSI; `package_msi::render` writes them). Deviation: a function, no state.

use crate::package_msi::{upgrade_code, Art};
use crate::rpm_spec::Obsolete;

/// One older product this MSI replaces: its `UpgradeCode` and the first version that is NOT replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replaced {
    pub code: String,
    pub below: String,
}

/// The rows of the Upgrade table for `replaces`: the `UpgradeCode` of the old product is made by the SAME function as when the old package was built, from its kind (`kind` of the entry, else the kind of the new package) and its package name (`id`). The new package never lists itself (its own `UpgradeCode` is already the line of `MajorUpgrade`).
///
/// # Errors
/// A text when the kind is unknown or the old code is the code of the new package.
pub fn replaced(art: Art, name: &str, old: &[Obsolete]) -> Result<Vec<Replaced>, String> {
    let own = upgrade_code(art, name);
    let mut out = Vec::new();
    for o in old {
        let kind = match &o.kind {
            None => art,
            Some(k) => Art::parse(k).ok_or_else(|| format!("unknown kind {k} in replaces"))?,
        };
        let code = upgrade_code(kind, &o.name);
        if code == own {
            return Err(format!("replaces {} is this package itself", o.name));
        }
        out.push(Replaced {
            code,
            below: o.below.clone(),
        });
    }
    out.sort_by(|a, b| a.code.cmp(&b.code));
    Ok(out)
}
