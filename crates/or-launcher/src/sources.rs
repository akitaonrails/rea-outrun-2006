//! Where OutRun 2006 legitimately comes from: the curated links behind
//! the "Get the game" row and `--get-game`.
//!
//! The game was delisted from Steam in October 2010 (Sega's Ferrari
//! licence) and was never released on GOG, so there is no store to buy
//! it from today; what the launcher can honestly do is point the player
//! who has no copy at the pages that know the game's situation, so a
//! search for "OutRun 2006 PC download" doesn't lead them to malware.
//! The links are the owner's, each checked live; a link that hands the
//! player a DRM-stripped build never goes in (the Tweaks EXE decision
//! in AGENTS.md is ours to *run*, not to distribute).

use rea_launcher::sources::Source;

/// The curated list: what the window shows under "Get the game" and
/// `--get-game` prints.
pub const SOURCES: &[Source] = &[
    Source {
        label: "PCGamingWiki",
        url: "https://pcgamingwiki.com/wiki/OutRun_2006:_Coast_2_Coast",
        note: Some("where the game went when it was delisted, and every fix it has"),
    },
    Source {
        label: "GOG Dreamlist",
        url: "https://www.gog.com/dreamlist/game/outrun-2006-coast-2-coast",
        note: Some("vote to bring it back"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curated_sources_are_valid() {
        rea_launcher::sources::validate_all(SOURCES).unwrap();
    }

    #[test]
    fn the_printed_text_names_the_game_and_every_source() {
        let text = rea_launcher::sources::printed("OutRun 2006: Coast 2 Coast", SOURCES);
        assert!(text.contains("Get OutRun 2006: Coast 2 Coast"));
        assert!(
            text.contains("PCGamingWiki: https://pcgamingwiki.com/wiki/OutRun_2006:_Coast_2_Coast")
        );
        assert!(text.contains(
            "GOG Dreamlist: https://www.gog.com/dreamlist/game/outrun-2006-coast-2-coast"
        ));
    }
}
