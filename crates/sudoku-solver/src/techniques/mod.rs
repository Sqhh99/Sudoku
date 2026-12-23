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
mod uniqueness;
mod wings;

use crate::step::Collector;
use crate::technique::Technique;
use fish::FishKind;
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
        FinnedXWing => fish::find(grid, 2, FishKind::Finned, out),
        FinnedSwordfish => fish::find(grid, 3, FishKind::Finned, out),
        FinnedJellyfish => fish::find(grid, 4, FishKind::Finned, out),
        SashimiXWing => fish::find(grid, 2, FishKind::Sashimi, out),
        SashimiSwordfish => fish::find(grid, 3, FishKind::Sashimi, out),
        SashimiJellyfish => fish::find(grid, 4, FishKind::Sashimi, out),
        RemotePair => chains::remote_pair(grid, out),
        BugPlusOne => uniqueness::bug_plus_one(grid, out),
        Skyscraper | TwoStringKite | TurbotFish => single_digit::turbot_family(grid, technique, out),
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
        FrankenXWing => fish::find_franken(grid, technique, 2, false, out),
        FrankenSwordfish => fish::find_franken(grid, technique, 3, false, out),
        FinnedFrankenXWing => fish::find_franken(grid, technique, 2, true, out),
        FinnedFrankenSwordfish => fish::find_franken(grid, technique, 3, true, out),
        ForcingChain => forcing::forcing_chain(grid, out),
        ForcingNet => forcing::forcing_net(grid, out),
        BruteForce => forcing::brute_force(grid, out),
    }
}
