use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Regulations, Tally};

use crate::InvestigatoryPowersAct;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(InvestigatoryPowersAct))
            .expect("held"),
    );
}

#[test]
fn it_probes_the_four_exposures_and_the_wire_each_cited_by_its_section() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&InvestigatoryPowersAct);
    assert!(probed.title().contains("2024"), "{}", probed.title());
    assert!(probed.rows().all(|row| row.citation.starts_with("Section")));
    let keys = probed.requirement("Who holds the keys").expect("asked");
    assert!(keys.citation.contains("2000"), "{}", keys.citation);
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 3,
            gap: 2,
            not_applicable: 0
        }
    );
}
