//! Technique finders. Each finder reports steps to a [`Collector`] and stops
//! as soon as the collector says so.

mod als;
mod chains;
mod coloring;
mod fish;
mod forcing;
mod intersections;
mod misc;
mod single_digit;
mod singles;
mod subsets;
mod templates;
mod uniqueness;
mod wings;

use crate::step::Collector;
use crate::technique::Technique;
use fish::{FishKind, Shape};
use std::ops::ControlFlow;
use sudoku_core::Grid;

/// Runs the finder for one technique.
pub fn find(technique: Technique, grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    use Technique::*;
    match technique {
        FullHouse => singles::full_house(grid, out),
        NakedSingle => singles::naked_single(grid, out),
        HiddenSingle => singles::hidden_single(grid, out),
        LockedPair => subsets::naked(grid, 2, true, out),
        LockedTriple => subsets::naked(grid, 3, true, out),
        LockedCandidatesPointing => intersections::pointing(grid, out),
        LockedCandidatesClaiming => intersections::claiming(grid, out),
        NakedPair => subsets::naked(grid, 2, false, out),
        NakedTriple => subsets::naked(grid, 3, false, out),
        NakedQuadruple => subsets::naked(grid, 4, false, out),
        HiddenPair => subsets::hidden(grid, 2, out),
        HiddenTriple => subsets::hidden(grid, 3, out),
        HiddenQuadruple => subsets::hidden(grid, 4, out),
        XWing => fish::find(grid, 2, FishKind::Basic, out),
        Swordfish => fish::find(grid, 3, FishKind::Basic, out),
        Jellyfish => fish::find(grid, 4, FishKind::Basic, out),
        Squirmbag => fish::find(grid, 5, FishKind::Basic, out),
        Whale => fish::find(grid, 6, FishKind::Basic, out),
        Leviathan => fish::find(grid, 7, FishKind::Basic, out),
        FinnedXWing => fish::find(grid, 2, FishKind::Finned, out),
        FinnedSwordfish => fish::find(grid, 3, FishKind::Finned, out),
        FinnedJellyfish => fish::find(grid, 4, FishKind::Finned, out),
        FinnedSquirmbag => fish::find(grid, 5, FishKind::Finned, out),
        FinnedWhale => fish::find(grid, 6, FishKind::Finned, out),
        FinnedLeviathan => fish::find(grid, 7, FishKind::Finned, out),
        SashimiXWing => fish::find(grid, 2, FishKind::Sashimi, out),
        SashimiSwordfish => fish::find(grid, 3, FishKind::Sashimi, out),
        SashimiJellyfish => fish::find(grid, 4, FishKind::Sashimi, out),
        SashimiSquirmbag => fish::find(grid, 5, FishKind::Sashimi, out),
        SashimiWhale => fish::find(grid, 6, FishKind::Sashimi, out),
        SashimiLeviathan => fish::find(grid, 7, FishKind::Sashimi, out),
        RemotePair => chains::remote_pair(grid, out),
        BugPlusOne => uniqueness::bug_plus_one(grid, out),
        Skyscraper | TwoStringKite | TurbotFish => single_digit::turbot_family(grid, technique, out),
        DualTwoStringKite => single_digit::dual_two_string_kite(grid, out),
        DualEmptyRectangle => single_digit::dual_empty_rectangle(grid, out),
        EmptyRectangle => single_digit::empty_rectangle(grid, out),
        WWing => wings::w_wing(grid, out),
        XyWing => wings::xy_wing(grid, out),
        XyzWing => wings::xyz_wing(grid, out),
        UniqueRectangle1 | UniqueRectangle2 | UniqueRectangle3 | UniqueRectangle4 | UniqueRectangle5
        | UniqueRectangle6 => uniqueness::unique_rectangle(grid, technique, out),
        HiddenRectangle => uniqueness::hidden_rectangle(grid, out),
        AvoidableRectangle1 | AvoidableRectangle2 => uniqueness::avoidable_rectangle(grid, technique, out),
        SueDeCoq => misc::sue_de_coq(grid, out),
        SimpleColors => coloring::simple_colors(grid, out),
        MultiColors => coloring::multi_colors(grid, out),
        XChain => chains::x_chain(grid, out),
        XyChain => chains::xy_chain(grid, out),
        NiceLoop => chains::nice_loop(grid, out),
        GroupedNiceLoop => chains::grouped_nice_loop(grid, out),
        AlsXz => als::als_xz(grid, out),
        AlsXyWing => als::als_xy_wing(grid, out),
        AlsXyChain => als::als_xy_chain(grid, out),
        DeathBlossom => als::death_blossom(grid, out),
        FrankenXWing => fish::find_complex(grid, technique, Shape::Franken, 2, false, out),
        FrankenSwordfish => fish::find_complex(grid, technique, Shape::Franken, 3, false, out),
        FrankenJellyfish => fish::find_complex(grid, technique, Shape::Franken, 4, false, out),
        FrankenSquirmbag => fish::find_complex(grid, technique, Shape::Franken, 5, false, out),
        FrankenWhale => fish::find_complex(grid, technique, Shape::Franken, 6, false, out),
        FrankenLeviathan => fish::find_complex(grid, technique, Shape::Franken, 7, false, out),
        FinnedFrankenXWing => fish::find_complex(grid, technique, Shape::Franken, 2, true, out),
        FinnedFrankenSwordfish => fish::find_complex(grid, technique, Shape::Franken, 3, true, out),
        FinnedFrankenJellyfish => fish::find_complex(grid, technique, Shape::Franken, 4, true, out),
        FinnedFrankenSquirmbag => fish::find_complex(grid, technique, Shape::Franken, 5, true, out),
        FinnedFrankenWhale => fish::find_complex(grid, technique, Shape::Franken, 6, true, out),
        FinnedFrankenLeviathan => fish::find_complex(grid, technique, Shape::Franken, 7, true, out),
        MutantXWing => fish::find_complex(grid, technique, Shape::Mutant, 2, false, out),
        MutantSwordfish => fish::find_complex(grid, technique, Shape::Mutant, 3, false, out),
        MutantJellyfish => fish::find_complex(grid, technique, Shape::Mutant, 4, false, out),
        MutantSquirmbag => fish::find_complex(grid, technique, Shape::Mutant, 5, false, out),
        MutantWhale => fish::find_complex(grid, technique, Shape::Mutant, 6, false, out),
        MutantLeviathan => fish::find_complex(grid, technique, Shape::Mutant, 7, false, out),
        FinnedMutantXWing => fish::find_complex(grid, technique, Shape::Mutant, 2, true, out),
        FinnedMutantSwordfish => fish::find_complex(grid, technique, Shape::Mutant, 3, true, out),
        FinnedMutantJellyfish => fish::find_complex(grid, technique, Shape::Mutant, 4, true, out),
        FinnedMutantSquirmbag => fish::find_complex(grid, technique, Shape::Mutant, 5, true, out),
        FinnedMutantWhale => fish::find_complex(grid, technique, Shape::Mutant, 6, true, out),
        FinnedMutantLeviathan => fish::find_complex(grid, technique, Shape::Mutant, 7, true, out),
        ForcingChain => forcing::forcing_chain(grid, out),
        ForcingNet => forcing::forcing_net(grid, out),
        KrakenFish1 | KrakenFish2 => forcing::kraken_fish(grid, technique, out),
        TemplateSet => templates::template_set(grid, out),
        TemplateDelete => templates::template_delete(grid, out),
        BruteForce => forcing::brute_force(grid, out),
    }
}
