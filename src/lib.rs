#![forbid(unsafe_code)]
//! The Investigatory Powers Act 2016 (c. 25) of the United Kingdom, as
//! amended by the Investigatory Powers (Amendment) Act 2024 (c. 9), with
//! section 49 of the Regulation of Investigatory Powers Act 2000 (ADR-0072,
//! amendment 2026-12-09).
//!
//! A telecommunications operator — since 2024-10-14 also one whose system,
//! wherever it is, another uses to serve persons in the United Kingdom
//! (section 261(10)(c)) — takes the steps an interception warrant notifies
//! it of, whether or not it is in the United Kingdom (section 43(1) and
//! (3)); complies with a requirement to disclose communications data
//! (section 66), an authorization that may relate to conduct and persons
//! outside the United Kingdom (section 85(1)); retains communications data
//! a retention notice names, up to twelve months, enforceable against an
//! operator abroad since the 2024 Act omitted section 97(2) (sections 87(1)
//! and 97(1)); and keeps the capability a technical capability notice asks,
//! the removal of electronic protection it applied among it, which may be
//! given to a person outside the United Kingdom (section 253(5)(c) and
//! (8)), and may not disclose the notice (section 255(8)). Since 2025-06-20
//! a notification notice asks it to tell the Secretary of State of a change
//! it plans to its services or systems (section 258A). Section 49 of the
//! 2000 Act makes a person disclose a key or the information it protects.
//! The text is as legislation.gov.uk holds it current to 2026-12-08; the
//! European Union renewed its adequacy decisions for the United Kingdom on
//! 2025-12-19, to 2031-12-27.
//!
//! Its duties fall on operators, never on the installation; what the Quest
//! probes is the installation's exposure, through xmip-core-report-exposure's four
//! exposure requirements, each cited here, and the wire.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// The Investigatory Powers Act.
#[derive(Clone, Copy, Debug)]
pub struct InvestigatoryPowersAct;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "Sections 66, 85(1), 87(1) and 97(1)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Section 253(5)(c) and (8); section 49 of the Regulation of Investigatory \
                   Powers Act 2000",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "Sections 43(1) and (3) and 261(10)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Sections 253(5) and (8) and 258A",
    },
    &EncryptionInTransit {
        citation: "Sections 43(1) and 136",
    },
];

impl Regulation for InvestigatoryPowersAct {
    fn name(&self) -> &'static str {
        "Investigatory Powers Act"
    }

    fn title(&self) -> &'static str {
        "The Investigatory Powers Act 2016 (United Kingdom), as amended by the Investigatory \
         Powers (Amendment) Act 2024, with section 49 of the Regulation of Investigatory Powers \
         Act 2000"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
