// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::failure::Failure;
use crate::warrants::rule::Rule;

// What a rule decides, once every signature in the evidence is genuine (§7):
// any member is met by any signer; a quorum by at least its count of signers,
// short of it failing with the number behind the evidence; a signer named by
// signers naming it, failing with the signer otherwise.
pub struct RuleRows;

impl RuleRows {
    pub fn met(rule: Rule, signers: &[u64]) -> Result<(), Failure> {
        match rule {
            Rule::AtLeast { signers: quorum } if (signers.len() as u64) < quorum => {
                Err(Failure::RuleNotMet {
                    signers: signers.len() as u64,
                })
            }
            Rule::Named { signer } if !signers.contains(&signer) => {
                Err(Failure::NamedSignerAbsent { signer })
            }
            _ => Ok(()),
        }
    }

    // A rule asked of a threshold signature, behind which stand as many
    // signers as its group key's threshold, none of them named.
    pub fn met_by_threshold(rule: Rule, threshold: u64) -> Result<(), Failure> {
        match rule {
            Rule::AtLeast { signers } if threshold < signers => {
                Err(Failure::RuleNotMet { signers: threshold })
            }
            Rule::Named { signer } => Err(Failure::NamedSignerAbsent { signer }),
            _ => Ok(()),
        }
    }
}
