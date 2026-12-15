//! rb: the command-line harness (crate `rb_harness`). This file is the dispatch table: one line
//! per subcommand (`cmd/<name>.rs`), in `rb --help` order within each group; and, in
//! [`packs`], the built-in era packs embedded in the binary.
use rb_harness::cmd::{self, Command};

mod packs;

const COMMANDS: &[&Command] = &[
    &cmd::run::CMD,
    &cmd::batch::CMD,
    &cmd::ab::CMD,
    &cmd::replay::CMD,
    &cmd::gallery::CMD,
    &cmd::validate::CMD,
    &cmd::chronology::CMD,
    &cmd::lodcheck::CMD,
    &cmd::scale::CMD,
    &cmd::battalion::CMD,
    &cmd::aid_station::CMD,
    &cmd::embark::CMD,
    &cmd::grounds::CMD,
    &cmd::day::CMD,
    &cmd::pigeon_post::CMD,
    &cmd::formation_day::CMD,
    &cmd::probe::CMD,
    &cmd::belief_track::CMD,
    &cmd::friend_track::CMD,
    &cmd::briefings::CMD,
    &cmd::witnesses::CMD,
    &cmd::facing::CMD,
    &cmd::cqb::CMD,
    &cmd::drill::CMD,
    &cmd::trace::CMD,
    &cmd::fingerprint::CMD,
    &cmd::xab::CMD,
    &cmd::memo::CMD,
    &cmd::validate_quick::CMD,
    &cmd::check_pack::CMD,
    &cmd::doctrine_diff::CMD,
    &cmd::fingerprint::ONE,
];

fn main() {
    rb_data::embed(packs::BUILTIN);
    rb_harness::dispatch(COMMANDS)
}

#[cfg(test)]
mod tests {
    /// Every built-in pack is embedded, with exactly the `*.toml` files of its directory in the
    /// source tree (which tests and `rb check-pack` without the binary read instead).
    #[test]
    fn embedded_tables_match_the_tree() {
        let ids: Vec<&str> = super::packs::BUILTIN.iter().map(|p| p.0).collect();
        assert_eq!(ids, rb_data::BUILTIN, "packs.rs and rb-data BUILTIN list the same packs");
        for (id, files) in super::packs::BUILTIN {
            let embedded = rb_data::Pack::from_files(files).unwrap_or_else(|e| panic!("embedded pack {id}: {e}"));
            let tree = rb_data::parse_builtin(id).unwrap().unwrap_or_else(|e| panic!("pack {id} in the tree: {e}"));
            assert_eq!(embedded.files, tree.files, "pack {id}: the files of data/eras/{id} and packs.rs");
            assert_eq!(embedded.hash, tree.hash, "pack {id}");
        }
    }
}
