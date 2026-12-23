//! The root view: owns the game and every piece of UI state, handles input
//! and orchestrates background work (generation and analysis).

use crate::actions::*;
use crate::board_style::{BoardPart, StylePart};
use crate::game::{Game, InputMode, Notes, Validity};
use crate::i18n::{Language, Locale, fill, tr};
use crate::persistence;
use crate::settings::{DigitFilter, Settings};
use crate::theme::{Appearance, ColorTheme, Theme, VisualEffect};
use crate::ui::board::{CellPress, Flash, Reveal};
use crate::ui::print::PrintForm;
use crate::ui::{liquid, motion};
use crate::window_glass::WindowGlass;
use gpui::{
    App, ClipboardItem, Context, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions, SharedString, Task, Window,
    prelude::*,
};
use rand::SeedableRng;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use sudoku_core::{Candidate, Cell, CellSet, DigitSet, Grid, Unit, col_of, row_of, units_of};
use sudoku_formats::puzzle_file::FileKind;
use sudoku_formats::text;
use sudoku_generator::{Generated, generate, training_profile};
use sudoku_solver::{
    BackdoorKind, Category, Difficulty, MAX_BACKDOOR_SIZE, SolveResult, Solver, SolverConfig, Step, Technique,
    find_backdoors,
};

/// Tabs of the side panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Steps,
    Path,
    Stats,
    /// The selected cell, enlarged.
    Cell,
}

/// Which steps the Steps tab lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepFilter {
    #[default]
    All,
    /// Everything but singles.
    Advanced,
    Singles,
}

impl StepFilter {
    pub const ALL: [StepFilter; 3] = [StepFilter::All, StepFilter::Advanced, StepFilter::Singles];

    pub fn accepts(self, technique: Technique) -> bool {
        let single = technique.category() == Category::Singles;
        match self {
            StepFilter::All => true,
            StepFilter::Advanced => !single,
            StepFilter::Singles => single,
        }
    }
}

/// Modal overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Settings,
    Solved,
}

/// Pages of the game menu: the main page, then one level deeper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPage {
    Main,
    NewGame,
    History,
    /// Copying and saving the puzzle in other formats.
    Share,
    /// Choosing techniques to train.
    Training,
    Savepoints,
    /// Pictures and documents.
    Print,
}

/// What the player is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    /// A puzzle of this level.
    Level(Difficulty),
    /// A puzzle for training.
    Exercise,
    /// The puzzles of a booklet.
    Booklet,
}

/// Sections of the settings dialog, in the order of its navigation rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPage {
    Appearance,
    /// Colours, font and symbols of the board.
    Board,
    Gameplay,
    /// Layout of the puzzles that are generated.
    Puzzles,
    Solver,
    Shortcuts,
    General,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 7] = [
        Self::Appearance,
        Self::Board,
        Self::Gameplay,
        Self::Puzzles,
        Self::Solver,
        Self::Shortcuts,
        Self::General,
    ];
}

/// A hint the player asked for.
pub struct HintState {
    pub step: Step,
    pub reveal: Reveal,
}

/// The digit pop-up of minimalist mode, anchored to a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigitPopup {
    pub cell: Cell,
    /// Opened with the right button: digits toggle notes in every selected
    /// cell. Otherwise they place a value in `cell`.
    pub notes: bool,
}

/// Where a previewed step comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewSource {
    /// Index into the solution path.
    Path(usize),
    /// The list of available steps.
    Available,
}

/// A step shown on the board without changing the game (from the solution
/// path or the step list).
pub struct Preview {
    pub grid: Grid,
    pub step: Step,
    pub source: PreviewSource,
}

/// One step of the logical solution path and the grid it applies to.
pub struct PathEntry {
    pub before: Grid,
    pub step: Step,
}

/// Result of an analysis computed in the background, tagged with the grid
/// revision it belongs to.
pub enum Computed<T> {
    Idle,
    Running(#[allow(dead_code)] Task<()>),
    Ready { revision: u64, value: T },
}

impl<T> Computed<T> {
    pub fn value(&self, revision: u64) -> Option<&T> {
        match self {
            Computed::Ready { revision: r, value } if *r == revision => Some(value),
            _ => None,
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self, Computed::Running(_))
    }
}

/// The search for backdoors in the Stats tab.
pub struct Backdoors {
    pub kind: BackdoorKind,
    pub found: Computed<Vec<Vec<Candidate>>>,
    /// Stops the search early.
    cancel: Arc<AtomicBool>,
}

/// The side panel sliding open or shut.
#[derive(Clone, Copy, Debug)]
pub struct PanelMotion {
    /// How far open the panel was when the motion started (`0..=1`).
    from: f32,
    start: Instant,
}

pub struct Toast {
    pub text: String,
    pub id: u64,
}

pub struct SudokuApp {
    pub(crate) focus: FocusHandle,
    pub(crate) game: Game,
    /// Earlier games, most recently played first (not the current one).
    pub(crate) history: Vec<Game>,
    pub(crate) menu_page: MenuPage,
    /// Increases on every edit; invalidates cached analysis.
    pub(crate) revision: u64,
    /// Selected cells (several when drag- or ⌘-selecting).
    pub(crate) selection: CellSet,
    /// The most recently selected cell; arrow keys move from here.
    pub(crate) cursor: Option<Cell>,
    /// A drag-selection is in progress.
    dragging: bool,
    /// The current press has moved onto other cells (so it is a drag).
    drag_moved: bool,
    /// The current press added to the selection (⌘/⇧).
    press_extended: bool,
    /// Minimalist mode's digit pop-up.
    pub(crate) popup: Option<DigitPopup>,
    pub(crate) mode: InputMode,
    /// Manual colouring mode: swatches replace the digit keys.
    pub(crate) color_mode: bool,
    /// Palette entry (`1..=6`) used when painting.
    pub(crate) active_color: u8,
    /// Highlight cells with exactly two notes.
    pub(crate) pairs_filter: bool,
    pub(crate) settings_page: SettingsPage,
    /// The technique whose level and score are open in the solver settings.
    pub(crate) edited_technique: Option<Technique>,
    pub(crate) filter_digit: Option<u8>,
    pub(crate) hint: Option<HintState>,
    pub(crate) hint_task: Option<Task<()>>,
    pub(crate) panel: Panel,
    /// Steps tab filter (kept for the session only).
    pub(crate) step_filter: StepFilter,
    /// Technique groups currently expanded in the Steps tab (all collapsed by default).
    pub(crate) expanded_step_groups: HashSet<Technique>,
    /// Path tab shows only steps harder than singles.
    pub(crate) path_key_only: bool,
    pub(crate) preview: Option<Preview>,
    pub(crate) overlay: Option<Overlay>,
    pub(crate) paused: bool,
    /// Givens being typed in for a custom puzzle.
    pub(crate) editor: Option<[u8; 81]>,

    pub(crate) path: Computed<Vec<PathEntry>>,
    pub(crate) all_steps: Computed<Vec<Step>>,
    /// Rating of the puzzle from its start position.
    pub(crate) rating: Computed<SolveResult>,
    /// The last search the player started, if any.
    pub(crate) backdoors: Option<Backdoors>,
    pub(super) print: PrintForm,
    /// What the palette of the Board settings changes.
    pub(crate) style_part: StylePart,
    /// Installed fonts, once the settings needed them.
    pub(super) fonts: Option<Rc<[SharedString]>>,
    /// Rating of the rest of the puzzle; `None` if it cannot be solved.
    pub(crate) remaining: Computed<Option<(Difficulty, u32)>>,

    cache: HashMap<Difficulty, Generated>,
    /// Background generators, with a flag to stop them early.
    refills: HashMap<Difficulty, (Task<()>, Arc<AtomicBool>)>,
    /// Computes everything again after the last change to the solver profile.
    solver_task: Option<Task<()>>,
    /// Generates new puzzles after the last change to their layout.
    layout_task: Option<Task<()>>,
    /// Searches for a training puzzle or for those of a booklet, and the flag
    /// to stop them.
    pub(super) search: Option<(Vec<Task<()>>, Arc<AtomicBool>)>,
    pub(crate) pending: Option<Pending>,

    pub(crate) settings: Settings,
    /// Disabled by the snapshot tool so scripted runs leave preferences alone.
    pub(crate) persist_settings: bool,
    /// Draw Windows window chrome: app buttons on the left of the title bar
    /// and our own caption buttons on the right. Set on Windows; the snapshot
    /// tool can turn it on elsewhere to look at the layout.
    pub(crate) windows_chrome: bool,
    pub(crate) toast: Option<Toast>,
    toast_counter: u64,
    /// The digit placed last, for its landing animation.
    pub(crate) placed: Option<(Cell, u64)>,
    /// Wave over the units completed by the last placement.
    pub(crate) flash: Option<Flash>,
    /// Counter that restarts the board animations.
    motion_serial: u64,
    /// Set by [`Self::animate_placement`] so that the following
    /// [`Self::edited`] keeps the animation it started.
    fresh_motion: bool,
    panel_motion: Option<PanelMotion>,
    /// The system's glass behind the window, with the liquid glass effect.
    window_glass: Option<WindowGlass>,
    _ticker: Task<()>,
    _subscriptions: Vec<gpui::Subscription>,
}

impl Drop for SudokuApp {
    fn drop(&mut self) {
        self.save_games();
        for (_, cancel) in self.refills.values() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.cancel_backdoors();
        self.stop_waiting();
    }
}

impl Focusable for SudokuApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl SudokuApp {
    /// `persist` controls whether settings and games are written to disk.
    pub fn new(settings: Settings, persist: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);

        // Redraw the clock twice a second while it runs.
        let ticker = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                let alive = this.update(cx, |this, cx| {
                    if this.game.clock.is_running() {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });

        // Stop the clock while the window is in the background.
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.resume_clock();
            } else {
                this.game.clock.stop();
                this.save_games();
            }
            cx.notify();
        });

        // Follow the system appearance unless the player picked one.
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            if this.settings.appearance.is_none() {
                this.apply_theme(window, cx);
            }
        });

        let window_glass = (settings.visual_effect == VisualEffect::Liquid)
            .then(|| WindowGlass::new(window, cx))
            .flatten();
        let mut app = Self {
            focus,
            game: Game::new(Grid::empty()),
            history: persistence::load_history(persist)
                .into_iter()
                .filter(Game::worth_keeping)
                .collect(),
            menu_page: MenuPage::Main,
            revision: 0,
            selection: CellSet::EMPTY,
            cursor: None,
            dragging: false,
            drag_moved: false,
            press_extended: false,
            popup: None,
            mode: InputMode::Value,
            color_mode: false,
            active_color: 1,
            pairs_filter: false,
            settings_page: SettingsPage::Appearance,
            edited_technique: None,
            filter_digit: None,
            hint: None,
            hint_task: None,
            panel: Panel::Steps,
            step_filter: StepFilter::All,
            expanded_step_groups: HashSet::new(),
            path_key_only: false,
            preview: None,
            overlay: None,
            paused: false,
            editor: None,
            path: Computed::Idle,
            all_steps: Computed::Idle,
            rating: Computed::Idle,
            backdoors: None,
            print: PrintForm::default(),
            style_part: StylePart::Board(BoardPart::Givens),
            fonts: None,
            remaining: Computed::Idle,
            cache: HashMap::new(),
            refills: HashMap::new(),
            solver_task: None,
            layout_task: None,
            search: None,
            pending: None,
            settings,
            persist_settings: persist,
            windows_chrome: cfg!(target_os = "windows"),
            toast: None,
            toast_counter: 0,
            placed: None,
            flash: None,
            motion_serial: 0,
            fresh_motion: false,
            panel_motion: None,
            window_glass,
            _ticker: ticker,
            _subscriptions: vec![activation, appearance],
        };
        // Pick up where the player left off, or start a fresh game.
        match persistence::load_current().filter(|g| g.validity() == Validity::Unique && !g.is_complete()) {
            Some(saved) => {
                app.start_game(saved, cx);
                app.rate_current(cx);
                app.open_menu(cx);
            }
            None => app.request_game(Difficulty::Medium, cx),
        }
        for d in Difficulty::ALL {
            app.refill(d, cx);
        }
        app
    }

    // ----------------------------------------------------------------- state

    /// The grid shown on the board.
    pub(crate) fn display_grid(&self) -> Grid {
        if let Some(values) = &self.editor {
            return Grid::from_values(values);
        }
        match &self.preview {
            Some(p) => p.grid.clone(),
            None => self.game.grid().clone(),
        }
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.pending.is_some()
    }

    fn resume_clock(&mut self) {
        let playable = !self.paused && self.editor.is_none() && !self.game.is_complete() && !self.is_busy();
        if playable {
            self.game.clock.start();
        }
    }

    /// Called after every change to the game grid.
    pub(super) fn edited(&mut self, cx: &mut Context<Self>) {
        self.revision += 1;
        self.cancel_backdoors();
        self.hint = None;
        self.hint_task = None;
        self.preview = None;
        self.expanded_step_groups.clear();
        if !std::mem::take(&mut self.fresh_motion) {
            self.placed = None;
            self.flash = None;
        }
        if self.game.is_complete() {
            self.game.clock.stop();
            self.record_history(self.game.clone());
            // A wave over the whole board, then the summary.
            let origin = self.placed.map(|(c, _)| c).or(self.cursor).unwrap_or(40);
            self.motion_serial += 1;
            let flash = Flash {
                origin,
                cells: CellSet::ALL,
                serial: self.motion_serial,
            };
            self.flash = Some(flash);
            self.clear_selection();
            let delay = if cx.reduce_motion() {
                Duration::ZERO
            } else {
                Duration::from_secs_f32(flash.total() * 0.8)
            };
            let revision = self.revision;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(delay).await;
                let _ = this.update(cx, |this, cx| {
                    if this.revision == revision
                        && this.game.is_complete()
                        && this.overlay.is_none()
                        && !this.menu_visible()
                    {
                        this.overlay = Some(Overlay::Solved);
                        cx.notify();
                    }
                });
            })
            .detach();
        } else {
            self.resume_clock();
        }
        self.save_games();
        self.ensure_analysis(cx);
        cx.notify();
    }

    /// Starts the landing animation of a digit just placed in `cell`, with
    /// a wave over every row, column and box it completed. Call it right
    /// before [`Self::edited`].
    fn animate_placement(&mut self, cell: Cell) {
        self.motion_serial += 1;
        let serial = self.motion_serial;
        let grid = self.game.grid();
        let conflicts = self.game.conflicts();
        let completed = units_of(cell)
            .into_iter()
            .map(Unit::cells)
            .filter(|u| u.iter().all(|c| grid.value(c) != 0) && !u.intersects(conflicts))
            .fold(CellSet::EMPTY, CellSet::union);
        self.placed = Some((cell, serial));
        self.flash = (!completed.is_empty()).then_some(Flash {
            origin: cell,
            cells: completed,
            serial,
        });
        self.fresh_motion = true;
    }

    /// How far open the side panel is, mid-slide or at rest. `0..=1`, and with
    /// liquid glass a bit more when it swings open.
    fn panel_position(&self) -> (f32, bool) {
        let target = if self.settings.panel_open && !self.settings.minimal_mode {
            1.0
        } else {
            0.0
        };
        let Some(m) = self.panel_motion else {
            return (target, true);
        };
        let liquid = self.settings.visual_effect == VisualEffect::Liquid;
        let duration = if liquid { motion::SWING } else { motion::PANEL };
        let t = m.start.elapsed().as_secs_f32() / duration.as_secs_f32();
        if t >= 1.0 {
            return (target, true);
        }
        let way = if liquid {
            motion::wobble(t, 7.0)
        } else {
            gpui::ease_in_out(t)
        };
        ((m.from + (target - m.from) * way).max(0.0), false)
    }

    /// Side panel openness for this frame; keeps frames coming while it
    /// slides.
    pub(crate) fn panel_fraction(&mut self, window: &mut Window, cx: &App) -> f32 {
        let (position, done) = self.panel_position();
        if done || cx.reduce_motion() {
            self.panel_motion = None;
            return if self.settings.panel_open && !self.settings.minimal_mode {
                1.0
            } else {
                0.0
            };
        }
        window.request_animation_frame();
        position
    }

    /// Call before changing whether the side panel shows.
    fn start_panel_motion(&mut self) {
        let (from, _) = self.panel_position();
        self.panel_motion = Some(PanelMotion {
            from,
            start: Instant::now(),
        });
    }

    /// Writes the current game to disk.
    pub(crate) fn save_games(&self) {
        if !self.persist_settings {
            return;
        }
        let current = (self.game.validity() == Validity::Unique && !self.game.is_complete()).then_some(&self.game);
        persistence::save_current(current);
    }

    /// Puts `game` at the top of the history (replacing an older copy of
    /// it) and drops the oldest games past the limit.
    fn record_history(&mut self, mut game: Game) {
        if !game.worth_keeping() {
            return;
        }
        game.clock.stop();
        game.touch();
        self.history.retain(|g| g.id != game.id);
        if self.persist_settings {
            persistence::save_history_entry(&game);
        }
        self.history.insert(0, game);
        while self.history.len() > persistence::HISTORY_LIMIT {
            if let Some(old) = self.history.pop()
                && self.persist_settings
            {
                persistence::remove_history_entry(old.id);
            }
        }
    }

    // ------------------------------------------------------------ game menu

    /// Pauses and shows the game menu (continue / previous / new game).
    pub(crate) fn open_menu(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_some() {
            return;
        }
        self.paused = true;
        self.menu_page = MenuPage::Main;
        self.overlay = None;
        self.hint = None;
        self.game.clock.stop();
        self.save_games();
        cx.notify();
    }

    /// Hides the game menu and resumes play.
    pub(crate) fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.is_busy() {
            return;
        }
        self.paused = false;
        self.resume_clock();
        cx.notify();
    }

    /// Whether the game menu is showing.
    pub(crate) fn menu_visible(&self) -> bool {
        self.paused || self.is_busy()
    }

    /// Continues a game from the history; the current game takes its place
    /// there.
    pub(crate) fn resume_history(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(index) = self.history.iter().position(|g| g.id == id && g.in_progress()) else {
            return;
        };
        let game = self.history.remove(index);
        if self.persist_settings {
            persistence::remove_history_entry(id);
        }
        self.stop_waiting();
        self.start_game(game, cx);
        self.rate_current(cx);
    }

    /// Opens the game menu at the list of difficulties.
    pub(crate) fn open_new_game_menu(&mut self, cx: &mut Context<Self>) {
        self.open_menu(cx);
        self.menu_page = MenuPage::NewGame;
    }

    pub(crate) fn set_menu_page(&mut self, page: MenuPage, cx: &mut Context<Self>) {
        self.menu_page = page;
        cx.notify();
    }

    pub(crate) fn show_toast(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.toast_counter += 1;
        let id = self.toast_counter;
        self.toast = Some(Toast { text: text.into(), id });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(2600)).await;
            let _ = this.update(cx, |this, cx| {
                if this.toast.as_ref().is_some_and(|t| t.id == id) {
                    this.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    // ------------------------------------------------------------ new games

    /// Starts a game of `difficulty`, from the cache when possible.
    pub(crate) fn request_game(&mut self, difficulty: Difficulty, cx: &mut Context<Self>) {
        self.stop_waiting();
        self.overlay = None;
        self.paused = true;
        if let Some(generated) = self.cache.remove(&difficulty) {
            self.pending = None;
            self.load_generated(generated, cx);
        } else {
            self.pending = Some(Pending::Level(difficulty));
            self.game.clock.stop();
        }
        self.refill(difficulty, cx);
        cx.notify();
    }

    /// Stops waiting for a generated puzzle and returns to the menu.
    pub(crate) fn cancel_pending(&mut self, cx: &mut Context<Self>) {
        self.stop_waiting();
        cx.notify();
    }

    pub(super) fn stop_waiting(&mut self) {
        self.pending = None;
        if let Some((_, cancel)) = self.search.take() {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Generates a puzzle of `difficulty` in the background unless one is
    /// cached or already being generated.
    fn refill(&mut self, difficulty: Difficulty, cx: &mut Context<Self>) {
        if self.cache.contains_key(&difficulty) || self.refills.contains_key(&difficulty) {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let options = self.settings.generator(difficulty);
        let job = cx.background_spawn({
            let cancel = cancel.clone();
            async move {
                let mut rng = rand::rngs::StdRng::from_os_rng();
                generate(&options, &mut rng, &cancel)
            }
        });
        let task = cx.spawn(async move |this, cx| {
            let generated = job.await;
            let _ = this.update(cx, |this, cx| {
                this.refills.remove(&difficulty);
                let Some(generated) = generated else {
                    // Gave up: few puzzles, or none, have this level with the
                    // current solver profile.
                    if this.pending == Some(Pending::Level(difficulty)) {
                        this.pending = None;
                        let t = tr(cx);
                        this.show_toast(fill(t.toast_not_generated, &[&(t.difficulty_name)(difficulty)]), cx);
                    }
                    return;
                };
                if this.pending == Some(Pending::Level(difficulty)) {
                    this.pending = None;
                    this.load_generated(generated, cx);
                    this.refill(difficulty, cx);
                } else {
                    this.cache.insert(difficulty, generated);
                }
                cx.notify();
            });
        });
        self.refills.insert(difficulty, (task, cancel));
    }

    fn load_generated(&mut self, generated: Generated, cx: &mut Context<Self>) {
        let game = Game::new(generated.puzzle.clone());
        self.start_rated(game, generated.rating, cx);
    }

    /// Starts a game whose rating is known.
    pub(super) fn start_rated(&mut self, mut game: Game, rating: SolveResult, cx: &mut Context<Self>) {
        game.difficulty = Some(rating.difficulty);
        game.score = Some(rating.score);
        self.start_game(game, cx);
        self.rating = Computed::Ready {
            revision: 0,
            value: rating,
        };
    }

    /// Replaces the current game. The old one goes into the history if it
    /// was played, so it can be resumed (or looked back on) from the menu.
    pub(super) fn start_game(&mut self, game: Game, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.game, game);
        self.record_history(old);
        self.game.touch();
        self.revision = 0;
        self.clear_selection();
        self.filter_digit = None;
        self.popup = None;
        self.hint = None;
        self.hint_task = None;
        self.preview = None;
        self.expanded_step_groups.clear();
        self.paused = false;
        self.editor = None;
        self.overlay = None;
        self.path = Computed::Idle;
        self.all_steps = Computed::Idle;
        self.expanded_step_groups.clear();
        self.rating = Computed::Idle;
        self.remaining = Computed::Idle;
        self.cancel_backdoors();
        if self.game.validity() == Validity::Unique {
            self.game.clock.start();
        }
        self.save_games();
        self.ensure_analysis(cx);
        cx.notify();
    }

    /// The solver with the player's profile, adapted to an exercise.
    pub(super) fn solver(&self) -> Solver {
        Solver::new(training_profile(&self.settings.solver, &self.game.training))
    }

    /// Rates the current puzzle from its start position in the background.
    fn rate_current(&mut self, cx: &mut Context<Self>) {
        let puzzle = self.game.grid().puzzle();
        let solver = self.solver();
        let job = cx.background_spawn(async move { solver.solve(&puzzle) });
        let task = cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                if this.game.validity() == Validity::Unique {
                    this.game.difficulty = Some(result.difficulty);
                    this.game.score = Some(result.score);
                }
                this.rating = Computed::Ready {
                    revision: 0,
                    value: result,
                };
                cx.notify();
            });
        });
        self.rating = Computed::Running(task);
    }

    /// Loads a puzzle given by the player (pasted, typed in or from a file)
    /// with the progress in it, and rates it.
    pub(crate) fn load_custom(&mut self, puzzle: Grid, cx: &mut Context<Self>) {
        let game = Game::from_position(&puzzle);
        match game.validity() {
            Validity::Invalid => {
                self.show_toast(tr(cx).toast_no_solution, cx);
                return;
            }
            Validity::Multiple => self.show_toast(tr(cx).toast_multiple, cx),
            Validity::Unique => {}
        }
        self.stop_waiting();
        self.start_game(game, cx);
        self.rate_current(cx);
    }

    #[cfg(feature = "snapshot")]
    pub(crate) fn load_custom_for_snapshot(&mut self, puzzle: Grid, cx: &mut Context<Self>) {
        self.load_custom(puzzle, cx);
    }

    /// Opens the puzzle editor. It is started from the game menu, which
    /// closes so the board can be edited; the clock stays stopped until the
    /// puzzle is finished or the editor cancelled.
    pub(crate) fn start_editor(&mut self, cx: &mut Context<Self>) {
        self.overlay = None;
        self.stop_waiting();
        self.paused = false;
        self.game.clock.stop();
        self.editor = Some([0; 81]);
        self.select_single(0);
        self.preview = None;
        self.hint = None;
        cx.notify();
    }

    pub(crate) fn finish_editor(&mut self, cx: &mut Context<Self>) {
        let Some(values) = self.editor.take() else { return };
        let grid = Grid::from_values(&values);
        if let Some((digit, unit)) = grid.first_conflict() {
            self.editor = Some(values);
            self.show_toast(fill(tr(cx).toast_digit_twice, &[&digit, &unit]), cx);
            return;
        }
        if 81 - grid.unsolved_count() < 17 {
            self.editor = Some(values);
            self.show_toast(tr(cx).toast_min_givens, cx);
            return;
        }
        self.load_custom(grid, cx);
        if self.game.validity() == Validity::Invalid {
            self.editor = Some(values);
        }
    }

    pub(crate) fn cancel_editor(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        self.resume_clock();
        cx.notify();
    }

    // -------------------------------------------------------------- analysis

    /// Starts any background analysis the visible panel needs.
    pub(crate) fn ensure_analysis(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_some() || self.game.validity() == Validity::Invalid {
            return;
        }
        let revision = self.revision;
        let solver = self.solver();
        match self.panel {
            Panel::Path if self.path.value(revision).is_none() => {
                let grid = self.game.grid().clone();
                let job = cx.background_spawn(async move {
                    let result = solver.solve(&grid);
                    let mut g = grid;
                    result
                        .steps
                        .into_iter()
                        .map(|step| {
                            let before = g.clone();
                            step.apply(&mut g);
                            PathEntry { before, step }
                        })
                        .collect::<Vec<_>>()
                });
                let task = cx.spawn(async move |this, cx| {
                    let value = job.await;
                    let _ = this.update(cx, |this, cx| {
                        this.path = Computed::Ready { revision, value };
                        cx.notify();
                    });
                });
                self.path = Computed::Running(task);
            }
            Panel::Steps if self.all_steps.value(revision).is_none() => {
                let grid = self.game.grid().clone();
                let job = cx.background_spawn(async move { solver.all_steps(&grid) });
                let task = cx.spawn(async move |this, cx| {
                    let value = job.await;
                    let _ = this.update(cx, |this, cx| {
                        this.all_steps = Computed::Ready { revision, value };
                        cx.notify();
                    });
                });
                self.all_steps = Computed::Running(task);
            }
            Panel::Stats if self.settings.remaining_difficulty && self.remaining.value(revision).is_none() => {
                let grid = self.game.grid().clone();
                let job = cx.background_spawn(async move {
                    let result = solver.solve(&grid);
                    result.solved.then_some((result.difficulty, result.score))
                });
                let task = cx.spawn(async move |this, cx| {
                    let value = job.await;
                    let _ = this.update(cx, |this, cx| {
                        this.remaining = Computed::Ready { revision, value };
                        cx.notify();
                    });
                });
                self.remaining = Computed::Running(task);
            }
            _ => {}
        }
    }

    /// Searches the current position for backdoors.
    pub(crate) fn search_backdoors(&mut self, kind: BackdoorKind, cx: &mut Context<Self>) {
        // Wrong digits have no backdoors; say so at the price of a hint.
        if !self.can_use_solving_aids() || self.reveal_wrong_entry(cx) {
            cx.notify();
            return;
        }
        self.cancel_backdoors();
        let cancel = Arc::new(AtomicBool::new(false));
        let grid = self.game.grid().clone();
        let revision = self.revision;
        let job = cx.background_spawn({
            let cancel = cancel.clone();
            async move { find_backdoors(&grid, kind, MAX_BACKDOOR_SIZE, &cancel) }
        });
        let task = cx.spawn(async move |this, cx| {
            let value = job.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                if let Some(search) = &mut this.backdoors {
                    search.found = Computed::Ready { revision, value };
                }
                cx.notify();
            });
        });
        self.backdoors = Some(Backdoors {
            kind,
            found: Computed::Running(task),
            cancel,
        });
        cx.notify();
    }

    fn cancel_backdoors(&mut self) {
        if let Some(search) = self.backdoors.take() {
            search.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Selects the cells of a backdoor on the board.
    pub(crate) fn select_backdoor(&mut self, backdoor: &[Candidate], cx: &mut Context<Self>) {
        self.selection = backdoor.iter().map(|c| c.cell).collect();
        self.cursor = backdoor.last().map(|c| c.cell);
        self.filter_digit = None;
        cx.notify();
    }

    pub(crate) fn set_panel(&mut self, panel: Panel, cx: &mut Context<Self>) {
        self.panel = panel;
        if panel != Panel::Path && panel != Panel::Steps {
            self.preview = None;
        }
        self.ensure_analysis(cx);
        cx.notify();
    }

    pub(crate) fn set_step_filter(&mut self, filter: StepFilter, cx: &mut Context<Self>) {
        self.step_filter = filter;
        // Drop a preview the new filter hides.
        if self
            .preview
            .as_ref()
            .is_some_and(|p| p.source == PreviewSource::Available && !filter.accepts(p.step.technique))
        {
            self.preview = None;
        }
        cx.notify();
    }

    pub(crate) fn toggle_step_group(&mut self, technique: Technique, cx: &mut Context<Self>) {
        if !self.expanded_step_groups.remove(&technique) {
            self.expanded_step_groups.insert(technique);
        }
        cx.notify();
    }

    pub(crate) fn toggle_path_key_only(&mut self, cx: &mut Context<Self>) {
        self.path_key_only = !self.path_key_only;
        // Drop a preview of a single the filter now hides.
        if self.path_key_only
            && let Some(Preview {
                source: PreviewSource::Path(_),
                step,
                ..
            }) = &self.preview
            && step.technique.category() == Category::Singles
        {
            self.preview = None;
        }
        cx.notify();
    }

    pub(crate) fn preview_path_step(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(entries) = self.path.value(self.revision) else {
            return;
        };
        let Some(entry) = entries.get(index) else { return };
        self.preview = Some(Preview {
            grid: entry.before.clone(),
            step: entry.step.clone(),
            source: PreviewSource::Path(index),
        });
        cx.notify();
    }

    pub(crate) fn preview_step(&mut self, step: Step, cx: &mut Context<Self>) {
        self.preview = Some(Preview {
            grid: self.game.grid().clone(),
            step,
            source: PreviewSource::Available,
        });
        cx.notify();
    }

    pub(crate) fn apply_preview(&mut self, cx: &mut Context<Self>) {
        let Some(preview) = self.preview.take() else { return };
        if preview.grid == *self.game.grid() && self.game.apply_step(&preview.step) {
            self.edited(cx);
        }
        cx.notify();
    }

    // ------------------------------------------------------------------ hints

    pub(crate) fn hint(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_some() || self.paused || self.game.is_complete() {
            return;
        }
        self.preview = None;
        if let Some(hint) = &mut self.hint {
            hint.reveal = Reveal::Full;
            cx.notify();
            return;
        }
        if self.hint_task.is_some() {
            return;
        }
        if self.reveal_wrong_entry(cx) {
            return;
        }
        let grid = self.game.grid().clone();
        let revision = self.revision;
        let solver = self.solver();
        let job = cx.background_spawn(async move { solver.next_step(&grid) });
        self.hint_task = Some(cx.spawn(async move |this, cx| {
            let step = job.await;
            let _ = this.update(cx, |this, cx| {
                this.hint_task = None;
                if this.revision != revision {
                    return;
                }
                match step {
                    Some(step) => {
                        this.game.hints_used += 1;
                        this.hint = Some(HintState {
                            step,
                            reveal: Reveal::Area,
                        });
                    }
                    // Without guessing, the enabled techniques may not do.
                    None if !this.settings.solver.rule(Technique::BruteForce).solve => {
                        this.show_toast(tr(cx).toast_no_step_enabled, cx)
                    }
                    None => this.show_toast(tr(cx).toast_no_step, cx),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// A wrong digit makes every further hint meaningless, so solving aids
    /// point it out instead. This is the only place the solution is
    /// revealed, and it costs a hint like any other. Returns whether a wrong
    /// entry was found.
    fn reveal_wrong_entry(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(&cell) = self.game.wrong_cells().first() else {
            return false;
        };
        self.game.hints_used += 1;
        self.select_single(cell);
        self.filter_digit = None;
        let name = sudoku_core::cell_name(cell);
        self.show_toast(fill(tr(cx).toast_wrong_entry, &[&name]), cx);
        true
    }

    pub(super) fn can_use_solving_aids(&self) -> bool {
        self.editor.is_none() && !self.paused && !self.game.is_complete() && self.game.validity() == Validity::Unique
    }

    /// Every single available in `grid`, applied repeatedly when
    /// `until_stuck` is set.
    fn collect_singles(grid: &Grid, until_stuck: bool) -> Vec<Step> {
        let solver = Solver::new(SolverConfig::singles_only());
        let mut g = grid.clone();
        let mut all = Vec::new();
        loop {
            let steps = solver.all_steps(&g);
            if steps.is_empty() {
                break;
            }
            for step in &steps {
                step.apply(&mut g);
            }
            all.extend(steps);
            if !until_stuck {
                break;
            }
        }
        all
    }

    /// Places every single available right now (one undo step, one hint).
    pub(crate) fn set_all_singles(&mut self, cx: &mut Context<Self>) {
        if !self.can_use_solving_aids() || self.reveal_wrong_entry(cx) {
            return;
        }
        self.apply_singles(false, cx);
    }

    /// Places singles until a real technique is needed, then shows that
    /// step as a hint.
    pub(crate) fn solve_to_next_technique(&mut self, cx: &mut Context<Self>) {
        if !self.can_use_solving_aids() || self.reveal_wrong_entry(cx) {
            return;
        }
        self.apply_singles(true, cx);
        if !self.game.is_complete() {
            self.hint(cx);
        }
    }

    fn apply_singles(&mut self, until_stuck: bool, cx: &mut Context<Self>) {
        let steps = Self::collect_singles(self.game.grid(), until_stuck);
        let before = self.game.grid().unsolved_count();
        if steps.is_empty() || !self.game.apply_steps(&steps) {
            if !until_stuck {
                self.show_toast(tr(cx).toast_no_singles, cx);
            }
            return;
        }
        let placed = before - self.game.grid().unsolved_count();
        // `solve_to_next_technique` counts its hint when the hint appears.
        if !until_stuck || self.game.is_complete() {
            self.game.hints_used += 1;
        }
        self.clear_selection();
        self.edited(cx);
        self.show_toast(fill(tr(cx).toast_singles_placed, &[&placed]), cx);
    }

    // ------------------------------------------------------------- colouring

    pub(crate) fn toggle_color_mode(&mut self, cx: &mut Context<Self>) {
        // Colouring needs the keypad's swatches, which minimalist mode hides.
        if self.settings.minimal_mode {
            return;
        }
        self.color_mode = !self.color_mode;
        cx.notify();
    }

    pub(crate) fn toggle_pairs_filter(&mut self, cx: &mut Context<Self>) {
        self.pairs_filter = !self.pairs_filter;
        cx.notify();
    }

    /// Selects a swatch and paints the selected cells with it.
    pub(crate) fn pick_color(&mut self, color: u8, cx: &mut Context<Self>) {
        self.active_color = color;
        if !self.selection.is_empty() && self.editor.is_none() && self.game.paint_cells(self.selection, color) {
            self.colors_edited(cx);
        }
        cx.notify();
    }

    /// Paints (or unpaints) one note with the active swatch.
    pub(crate) fn paint_candidate(&mut self, cell: Cell, digit: u8, cx: &mut Context<Self>) {
        if self.editor.is_none() && self.game.paint_candidate(cell, digit, self.active_color) {
            self.colors_edited(cx);
        }
    }

    pub(crate) fn clear_colors(&mut self, cx: &mut Context<Self>) {
        if self.game.clear_colors() {
            self.colors_edited(cx);
        }
    }

    /// Colours are visual only: save them, but keep hints and analysis.
    fn colors_edited(&mut self, cx: &mut Context<Self>) {
        self.save_games();
        cx.notify();
    }

    pub(crate) fn apply_hint(&mut self, cx: &mut Context<Self>) {
        if self.preview.is_some() {
            self.apply_preview(cx);
            return;
        }
        let Some(hint) = self.hint.take() else {
            self.hint(cx);
            return;
        };
        let placed = hint.step.placements.first().map(|p| p.cell);
        if let Some(cell) = placed {
            self.select_single(cell);
        }
        if self.game.apply_step(&hint.step) {
            if let Some(cell) = placed {
                self.animate_placement(cell);
            }
            self.edited(cx);
        }
    }

    // ------------------------------------------------------------------ input

    pub(crate) fn clear_selection(&mut self) {
        self.selection = CellSet::EMPTY;
        self.cursor = None;
    }

    fn select_single(&mut self, cell: Cell) {
        self.selection = CellSet::single(cell);
        self.cursor = Some(cell);
    }

    /// Pencil marks to draw: the player's notes, or every logical candidate
    /// when "show all candidates" is on (and always while previewing a step).
    pub(crate) fn display_notes(&self) -> Notes {
        if self.editor.is_some() {
            return [DigitSet::EMPTY; 81];
        }
        let from_grid = |g: &Grid| std::array::from_fn(|c| g.candidates(c as u8));
        match &self.preview {
            Some(p) => from_grid(&p.grid),
            None if self.settings.auto_candidates => from_grid(self.game.grid()),
            None => *self.game.notes(),
        }
    }

    pub(crate) fn enter_digit(&mut self, digit: u8, as_note: bool, cx: &mut Context<Self>) {
        if self.paused || self.is_busy() {
            return;
        }
        let Some(cursor) = self.cursor.filter(|_| !self.selection.is_empty()) else {
            self.filter_digit = if self.filter_digit == Some(digit) {
                None
            } else {
                Some(digit)
            };
            cx.notify();
            return;
        };
        if let Some(values) = &mut self.editor {
            let v = &mut values[cursor as usize];
            *v = if *v == digit { 0 } else { digit };
            cx.notify();
            return;
        }
        self.preview = None;
        // Several selected cells always take notes: that is what
        // multi-selection is for.
        let notes = as_note || self.mode == InputMode::Notes || self.selection.len() > 1;
        let placing = !notes && self.game.grid().value(cursor) != digit;
        let changed = if notes {
            self.game.toggle_notes(self.selection, digit)
        } else if !placing {
            self.game.clear_cells(CellSet::single(cursor))
        } else {
            self.game.set_value(cursor, digit)
        };
        if changed {
            if !notes {
                self.filter_digit = Some(digit);
            }
            if placing {
                self.animate_placement(cursor);
            }
            self.edited(cx);
        }
    }

    /// Mouse press on a cell: select it (or extend the selection) and start
    /// a drag-selection.
    pub(crate) fn press_cell(&mut self, press: &CellPress, cx: &mut Context<Self>) {
        if self.paused {
            return;
        }
        let cell = press.cell;
        self.popup = None;
        self.drag_moved = false;
        self.press_extended = press.extend;
        if press.extend {
            if self.selection.contains(cell) {
                self.selection.remove(cell);
            } else {
                self.selection.insert(cell);
            }
            self.cursor = Some(cell);
            self.filter_digit = None;
        } else if self.selection == CellSet::single(cell) && !self.settings.minimal_mode {
            self.clear_selection();
            self.filter_digit = None;
        } else {
            self.select_single(cell);
            let v = self.display_grid().value(cell);
            self.filter_digit = (v != 0).then_some(v);
        }
        self.dragging = !self.selection.is_empty();
        cx.notify();
    }

    /// The pointer moved into `cell` with the button held.
    pub(crate) fn drag_to_cell(&mut self, cell: Cell, cx: &mut Context<Self>) {
        if !self.dragging || self.selection.contains(cell) {
            return;
        }
        self.selection.insert(cell);
        self.cursor = Some(cell);
        self.filter_digit = None;
        self.drag_moved = true;
        cx.notify();
    }

    fn end_drag(&mut self) {
        self.dragging = false;
    }

    /// Left button released over `cell`. In minimalist mode a plain click
    /// (not a drag or ⌘/⇧-click) opens the digit pop-up for values.
    pub(crate) fn release_cell(&mut self, cell: Cell, cx: &mut Context<Self>) {
        let plain_click = self.dragging && !self.drag_moved && !self.press_extended;
        if self.settings.minimal_mode && plain_click && self.selection == CellSet::single(cell) {
            self.open_popup(cell, false, cx);
        }
    }

    /// Right button pressed on `cell`: in minimalist mode, open the pop-up
    /// for notes, keeping a multi-selection that contains the cell.
    pub(crate) fn secondary_press_cell(&mut self, cell: Cell, cx: &mut Context<Self>) {
        if !self.settings.minimal_mode || self.paused || self.preview.is_some() {
            return;
        }
        if !self.selection.contains(cell) {
            self.select_single(cell);
            self.filter_digit = None;
        }
        self.open_popup(cell, true, cx);
    }

    fn open_popup(&mut self, cell: Cell, notes: bool, cx: &mut Context<Self>) {
        let grid = self.display_grid();
        let editable = if notes {
            self.editor.is_none() && self.selection.iter().any(|c| grid.value(c) == 0)
        } else {
            !grid.is_given(cell) || self.editor.is_some()
        };
        self.popup = editable.then_some(DigitPopup { cell, notes });
        cx.notify();
    }

    /// A digit chosen in the pop-up.
    pub(crate) fn popup_digit(&mut self, digit: u8, cx: &mut Context<Self>) {
        let Some(popup) = self.popup else { return };
        if popup.notes {
            // Stay open so several notes can be toggled in a row.
            if self.game.toggle_notes(self.selection, digit) {
                self.edited(cx);
            }
            cx.notify();
            return;
        }
        self.popup = None;
        self.select_single(popup.cell);
        if let Some(values) = &mut self.editor {
            let v = &mut values[popup.cell as usize];
            *v = if *v == digit { 0 } else { digit };
            cx.notify();
            return;
        }
        let placing = self.game.grid().value(popup.cell) != digit;
        let changed = if placing {
            self.game.set_value(popup.cell, digit)
        } else {
            self.game.clear_cells(CellSet::single(popup.cell))
        };
        if changed {
            self.filter_digit = Some(digit);
            if placing {
                self.animate_placement(popup.cell);
            }
            self.edited(cx);
        }
        cx.notify();
    }

    /// The pop-up's clear button: removes the value (value pop-up) or the
    /// notes of the selected empty cells (notes pop-up).
    pub(crate) fn popup_clear(&mut self, cx: &mut Context<Self>) {
        let Some(popup) = self.popup.take() else { return };
        if let Some(values) = &mut self.editor {
            values[popup.cell as usize] = 0;
            cx.notify();
            return;
        }
        let targets = if popup.notes {
            self.selection
                .iter()
                .filter(|&c| self.game.grid().value(c) == 0)
                .collect()
        } else {
            CellSet::single(popup.cell)
        };
        if self.game.clear_cells(targets) {
            self.edited(cx);
        }
        cx.notify();
    }

    pub(crate) fn toggle_minimal_mode(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings.minimal_mode;
        self.start_panel_motion();
        self.update_settings(|s| s.minimal_mode = on);
        self.popup = None;
        if on {
            self.color_mode = false;
        }
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        if ks.modifiers.platform || ks.modifiers.control {
            return;
        }
        let key = ks.key.as_str();
        // Shifted digits arrive as symbols on most layouts.
        let shifted = ["!", "@", "#", "$", "%", "^", "&", "*", "("];
        let digit = match key.parse::<u8>() {
            Ok(d @ 1..=9) => Some(d),
            _ => shifted.iter().position(|s| *s == key).map(|i| i as u8 + 1),
        };
        if let Some(d) = digit {
            if self.color_mode {
                if d <= crate::game::PALETTE_SIZE {
                    self.pick_color(d, cx);
                }
            } else {
                let as_note = ks.modifiers.shift || ks.modifiers.alt || shifted.contains(&key);
                self.enter_digit(d, as_note, cx);
            }
            cx.stop_propagation();
        }
    }

    fn move_selection(&mut self, dr: i8, dc: i8, cx: &mut Context<Self>) {
        let cell = self.cursor.unwrap_or(40);
        let r = (row_of(cell) as i8 + dr).rem_euclid(9) as u8;
        let c = (col_of(cell) as i8 + dc).rem_euclid(9) as u8;
        self.select_single(r * 9 + c);
        cx.notify();
    }

    pub(crate) fn erase(&mut self, cx: &mut Context<Self>) {
        if self.selection.is_empty() {
            return;
        }
        if self.color_mode {
            if self.editor.is_none() && self.game.paint_cells(self.selection, 0) {
                self.colors_edited(cx);
            }
            return;
        }
        if let Some(values) = &mut self.editor {
            for c in self.selection.iter() {
                values[c as usize] = 0;
            }
            cx.notify();
        } else if !self.paused && self.game.clear_cells(self.selection) {
            self.edited(cx);
        }
    }

    pub(crate) fn undo(&mut self, cx: &mut Context<Self>) {
        if !self.paused && self.editor.is_none() && self.game.undo() {
            self.overlay = None;
            self.edited(cx);
        }
    }

    pub(crate) fn redo(&mut self, cx: &mut Context<Self>) {
        if !self.paused && self.editor.is_none() && self.game.redo() {
            self.edited(cx);
        }
    }

    pub(crate) fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        if self.paused {
            self.close_menu(cx);
        } else {
            self.open_menu(cx);
        }
    }

    pub(crate) fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = Theme::get(cx).appearance.toggled();
        self.set_appearance(Some(next), window, cx);
    }

    /// `None` follows the system appearance.
    pub(crate) fn set_appearance(
        &mut self,
        appearance: Option<Appearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.update_settings(|s| s.appearance = appearance);
        self.apply_theme(window, cx);
    }

    pub(crate) fn set_color_theme(&mut self, color_theme: ColorTheme, window: &mut Window, cx: &mut Context<Self>) {
        self.update_settings(|s| s.color_theme = color_theme);
        self.apply_theme(window, cx);
    }

    pub(crate) fn set_visual_effect(&mut self, effect: VisualEffect, window: &mut Window, cx: &mut Context<Self>) {
        self.update_settings(|s| s.visual_effect = effect);
        self.apply_theme(window, cx);
    }

    /// Makes the window match the appearance, colour theme and effect in the
    /// settings.
    pub(super) fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Settings {
            appearance,
            color_theme,
            visual_effect,
            ..
        } = self.settings;
        let appearance = appearance.unwrap_or(Appearance::from_window(window.appearance()));
        if Theme::get(cx).effect != visual_effect {
            window.set_background_appearance(visual_effect.window_background());
            self.window_glass = (visual_effect == VisualEffect::Liquid)
                .then(|| WindowGlass::new(window, cx))
                .flatten();
        }
        let theme = Theme::new(color_theme, appearance, visual_effect);
        cx.set_global(theme.with_board_style(&self.settings.board));
        cx.notify();
    }

    pub(crate) fn set_language(&mut self, language: Language, window: &mut Window, cx: &mut Context<Self>) {
        cx.set_global(Locale(language));
        crate::menus::install(cx);
        window.set_window_title(tr(cx).app_name);
        self.update_settings(|s| s.language = language);
        cx.notify();
    }

    /// Restores every preference of the settings dialog (see
    /// [`Settings::reset`]). Saved games and the history are not settings and
    /// are never touched.
    pub(crate) fn reset_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let defaults = self.settings.reset();
        self.apply_settings(defaults, window, cx);
        self.show_toast(tr(cx).toast_settings_reset, cx);
    }

    /// Replaces all settings.
    fn apply_settings(&mut self, settings: Settings, window: &mut Window, cx: &mut Context<Self>) {
        if settings.minimal_mode != self.settings.minimal_mode {
            self.start_panel_motion();
            self.popup = None;
        }
        if settings.language != self.settings.language {
            self.set_language(settings.language, window, cx);
        }
        cx.set_reduce_motion(!settings.animations);
        let solver_changed = settings.solver != self.settings.solver;
        let layout_changed =
            settings.symmetry != self.settings.symmetry || settings.clue_pattern != self.settings.clue_pattern;
        self.update_settings(|s| *s = settings);
        self.apply_theme(window, cx);
        if solver_changed {
            self.solver_changed(cx);
        } else if layout_changed {
            self.layout_changed(cx);
        }
    }

    /// Lets the player pick a settings file to load.
    pub(crate) fn import_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let text = cx.background_spawn(async move { std::fs::read_to_string(path) }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.load_settings(&text.unwrap_or_default(), window, cx);
            });
        })
        .detach();
    }

    /// Applies the text of a settings file.
    pub(crate) fn load_settings(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.settings.import(text) {
            Some(settings) => {
                self.apply_settings(settings, window, cx);
                self.show_toast(tr(cx).toast_settings_imported, cx);
            }
            None => self.show_toast(tr(cx).toast_bad_settings, cx),
        }
    }

    /// Lets the player save the settings to a file.
    pub(crate) fn export_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = dirs::document_dir().or_else(dirs::home_dir).unwrap_or_default();
        let picked = cx.prompt_for_new_path(&folder, Some("sudoku-settings.txt"));
        let text = self.settings.export();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = picked.await else { return };
            let written = cx.background_spawn(async move { std::fs::write(path, text) }).await;
            let _ = this.update(cx, |this, cx| {
                let t = tr(cx);
                let message = match written {
                    Ok(()) => t.toast_settings_exported,
                    Err(_) => t.toast_not_written,
                };
                this.show_toast(message, cx);
            });
        })
        .detach();
    }

    /// Changes the solver profile.
    pub(crate) fn update_solver(&mut self, change: impl FnOnce(&mut SolverConfig), cx: &mut Context<Self>) {
        let mut solver = self.settings.solver.clone();
        change(&mut solver);
        if solver != self.settings.solver {
            self.update_settings(|s| s.solver = solver);
            self.solver_changed(cx);
        }
    }

    /// Forgets the puzzles generated in advance.
    fn drop_generated(&mut self) {
        for (_, (_, cancel)) in self.refills.drain() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.cache.clear();
    }

    /// Generates new puzzles in advance once the player pauses changing
    /// their layout.
    pub(super) fn layout_changed(&mut self, cx: &mut Context<Self>) {
        self.drop_generated();
        self.layout_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(600)).await;
            let _ = this.update(cx, |this, cx| {
                for d in Difficulty::ALL {
                    this.refill(d, cx);
                }
            });
        }));
        cx.notify();
    }

    pub(crate) fn set_digit_filter(&mut self, filter: DigitFilter, cx: &mut Context<Self>) {
        self.update_settings(|s| s.digit_filter = filter);
        cx.notify();
    }

    /// The key for the filter; says what it does now, as the board only
    /// shows it with a digit selected.
    fn cycle_digit_filter(&mut self, cx: &mut Context<Self>) {
        let filter = self.settings.digit_filter.next();
        self.set_digit_filter(filter, cx);
        let t = tr(cx);
        self.show_toast(
            format!("{}: {}", t.digit_filter, t.digit_filter_names[filter as usize]),
            cx,
        );
    }

    pub(crate) fn toggle_remaining_difficulty(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings.remaining_difficulty;
        self.update_settings(|s| s.remaining_difficulty = on);
        self.ensure_analysis(cx);
        cx.notify();
    }

    /// Drops everything computed with the old solver profile, and computes it
    /// again once the player pauses changing it.
    fn solver_changed(&mut self, cx: &mut Context<Self>) {
        self.drop_generated();
        self.remaining = Computed::Idle;
        self.hint = None;
        self.hint_task = None;
        self.preview = None;
        self.path = Computed::Idle;
        self.all_steps = Computed::Idle;
        self.rating = Computed::Idle;
        self.solver_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(600)).await;
            let _ = this.update(cx, |this, cx| {
                for d in Difficulty::ALL {
                    this.refill(d, cx);
                }
                if this.game.validity() == Validity::Unique {
                    this.rate_current(cx);
                }
                this.ensure_analysis(cx);
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(crate) fn toggle_side_panel(&mut self, cx: &mut Context<Self>) {
        self.start_panel_motion();
        let open = !self.settings.panel_open;
        self.update_settings(|s| s.panel_open = open);
        if open {
            self.ensure_analysis(cx);
        } else {
            self.preview = None;
        }
        cx.notify();
    }

    pub(crate) fn toggle_animations(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings.animations;
        self.update_settings(|s| s.animations = on);
        cx.set_reduce_motion(!on);
        cx.notify();
    }

    /// Whether this is a normal run rather than a scripted one.
    pub(super) fn persists(&self) -> bool {
        self.persist_settings
    }

    pub(super) fn update_settings(&mut self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings);
        if self.persist_settings {
            self.settings.save();
        }
    }

    pub(crate) fn toggle_mode(&mut self, cx: &mut Context<Self>) {
        self.mode = match self.mode {
            InputMode::Value => InputMode::Notes,
            InputMode::Notes => InputMode::Value,
        };
        cx.notify();
    }

    pub(crate) fn toggle_auto_candidates(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings.auto_candidates;
        self.update_settings(|s| s.auto_candidates = on);
        cx.notify();
    }

    pub(crate) fn toggle_highlight_conflicts(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings.highlight_conflicts;
        self.update_settings(|s| s.highlight_conflicts = on);
        cx.notify();
    }

    pub(crate) fn fill_notes(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_none() && self.game.fill_notes() {
            self.edited(cx);
            self.show_toast(tr(cx).toast_candidates_recomputed, cx);
        }
    }

    pub(crate) fn restart(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_some() {
            return;
        }
        if self.game.restart() {
            self.overlay = None;
            self.paused = false;
            self.edited(cx);
        } else if self.paused {
            self.close_menu(cx);
        }
    }

    pub(crate) fn reveal_solution(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_none() && self.game.reveal_solution() {
            self.edited(cx);
        }
    }

    pub(crate) fn copy_puzzle(&mut self, cx: &mut Context<Self>) {
        let text = match &self.editor {
            Some(values) => Grid::from_values(values).to_puzzle_string(),
            None => self.game.grid().to_puzzle_string(),
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.show_toast(tr(cx).toast_copied, cx);
    }

    pub(crate) fn paste_puzzle(&mut self, cx: &mut Context<Self>) {
        let text = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .unwrap_or_default();
        match text::read(&text) {
            Ok(grid) => {
                self.editor = None;
                self.load_custom(grid, cx);
            }
            Err(_) => self.show_toast(tr(cx).toast_bad_clipboard, cx),
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        // Close the topmost thing: overlay, preview, hint, pause, selection.
        let closed = self.popup.take().is_some()
            || self.overlay.take().is_some()
            || self.preview.take().is_some()
            || self.hint.take().is_some()
            || std::mem::take(&mut self.color_mode);
        if closed {
        } else if self.paused && self.menu_page != MenuPage::Main {
            self.menu_page = MenuPage::Main;
        } else if self.paused {
            self.close_menu(cx);
        } else {
            self.clear_selection();
            self.filter_digit = None;
        }
        cx.notify();
    }
}

impl Render for SudokuApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let fullscreen = window.is_fullscreen();
        let window_glass = self.window_glass.as_mut().map(|glass| {
            glass.sync(theme.appearance, fullscreen);
            gpui::div().absolute().inset_0().child(glass.element())
        });
        let content = gpui::div()
            .id("sudoku")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_action(cx.listener(|this, _: &NewGame, _, cx| this.open_new_game_menu(cx)))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
            .on_action(cx.listener(|this, _: &Redo, _, cx| this.redo(cx)))
            .on_action(cx.listener(|this, _: &Hint, _, cx| this.hint(cx)))
            .on_action(cx.listener(|this, _: &ApplyHint, _, cx| this.apply_hint(cx)))
            .on_action(cx.listener(|this, _: &ToggleNotes, _, cx| this.toggle_mode(cx)))
            .on_action(cx.listener(|this, _: &Erase, _, cx| this.erase(cx)))
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| this.move_selection(-1, 0, cx)))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| this.move_selection(1, 0, cx)))
            .on_action(cx.listener(|this, _: &MoveLeft, _, cx| this.move_selection(0, -1, cx)))
            .on_action(cx.listener(|this, _: &MoveRight, _, cx| this.move_selection(0, 1, cx)))
            .on_action(cx.listener(|this, _: &CopyPuzzle, _, cx| this.copy_puzzle(cx)))
            .on_action(cx.listener(|this, _: &PastePuzzle, _, cx| this.paste_puzzle(cx)))
            .on_action(cx.listener(|this, _: &OpenFile, _, cx| this.open_file(cx)))
            .on_action(cx.listener(|this, _: &CycleDigitFilter, _, cx| this.cycle_digit_filter(cx)))
            .on_action(cx.listener(|this, _: &CreateSavepoint, _, cx| this.create_savepoint(cx)))
            .on_action(cx.listener(|this, _: &ShowSavepoints, _, cx| this.show_savepoints(cx)))
            .on_action(cx.listener(|this, _: &NextExercise, _, cx| this.next_exercise(cx)))
            .on_action(cx.listener(|this, _: &SaveFile, _, cx| this.save_file(FileKind::Hodoku, cx)))
            .on_action(cx.listener(|this, _: &TogglePause, _, cx| this.toggle_pause(cx)))
            .on_action(cx.listener(|this, _: &ToggleTheme, window, cx| this.toggle_theme(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleCandidates, _, cx| this.toggle_auto_candidates(cx)))
            .on_action(cx.listener(|this, _: &ResetCandidates, _, cx| this.fill_notes(cx)))
            .on_action(cx.listener(|this, _: &ToggleColorMode, _, cx| this.toggle_color_mode(cx)))
            .on_action(cx.listener(|this, _: &ToggleMinimalMode, _, cx| this.toggle_minimal_mode(cx)))
            .on_action(cx.listener(|this, _: &TogglePairsFilter, _, cx| this.toggle_pairs_filter(cx)))
            .on_action(cx.listener(|this, _: &SetAllSingles, _, cx| this.set_all_singles(cx)))
            .on_action(cx.listener(|this, _: &SolveToNextTechnique, _, cx| this.solve_to_next_technique(cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| {
                this.overlay = Some(Overlay::Settings);
                cx.notify();
            }))
            // Clicking anywhere that is not the board or keypad deselects;
            // those areas stop the event before it gets here.
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if !this.selection.is_empty() || this.filter_digit.is_some() || this.popup.is_some() {
                        this.clear_selection();
                        this.filter_digit = None;
                        this.popup = None;
                        cx.notify();
                    }
                }),
            )
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(|this, _, _, cx| {
                    if this.popup.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(|this, _, _, _| this.end_drag()))
            .on_action(cx.listener(|this, _: &Restart, _, cx| this.restart(cx)))
            .on_action(cx.listener(|this, _: &RevealSolution, _, cx| this.reveal_solution(cx)))
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.dismiss(cx)))
            .on_action(cx.listener(|this, _: &ToggleSidePanel, _, cx| this.toggle_side_panel(cx)))
            .on_action(cx.listener(|this, _: &NextLanguage, window, cx| {
                let next = this.settings.language.next();
                this.set_language(next, window, cx);
            }))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(theme.window)
            .text_color(theme.text)
            .child(self.render_title_bar(window, cx))
            .child(self.render_body(window, cx))
            .children(self.render_overlay(window, cx))
            .children(self.render_toast(cx))
            // Last, so the caption buttons stay usable above any dialog.
            .children(self.windows_chrome.then(|| self.render_caption_buttons(window, cx)))
            // The drop that follows the pointer flows over everything.
            .children(liquid::surface(&theme))
            // Keeps the mouse from the glass below.
            .when(window_glass.is_some(), |el| el.occlude());
        gpui::div().size_full().relative().children(window_glass).child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::StepFilter;
    use sudoku_solver::Technique;

    #[test]
    fn step_filter_splits_singles_from_the_rest() {
        let singles = [Technique::FullHouse, Technique::NakedSingle, Technique::HiddenSingle];
        for &tech in Technique::ALL {
            let single = singles.contains(&tech);
            assert!(StepFilter::All.accepts(tech));
            assert_eq!(StepFilter::Singles.accepts(tech), single, "{tech:?}");
            assert_eq!(StepFilter::Advanced.accepts(tech), !single, "{tech:?}");
        }
    }
}
