//! The canvas: draw shapes, join them, and use them again.

use yuragi_diagrams::data;
mod ui;

pub use data::models::{
    Animation, Background, Beat, Block, BlockKind, Check, Chip, ChipKind, CircuitGroup,
    CircuitKind, Clip, Condition, Connector, ConnectorLook, Contour, Cube, CubeKind, Desk,
    DeskPlace, DevicePlaces, Diagram, Drawing, Effect, End, Event, Expression, Fade, Film,
    FilmGrip, FilmLine, FilmPiece, FilmPoint, FilmProperty, Flow, Formula, FormulaTarget,
    GestureKind, GestureMove, Gestures, InspectorPart, Knot, Label, Layer, Lesson, LessonStep,
    Library, LineStyle, LineWay, Looks, Math, Noise, NoiseId, ObjectId, OwnAnimation, OwnId, Page,
    PageWay, Paint, PanelKind, PanelSpot, Pattern, Picture, Pin, PinId, Plan, Pose, Reach, Reading,
    ReadyNoise, Recipe, Rule, SavedCurve, Script, Shape, ShapeKind, ShiftWay, Side, Sign, Signal,
    Skin, Slot, Sound, SoundClip, Source, StateTag, Step, Story, StoryKind, TaleKind, Task, Tech,
    TechKind, TechMove, Texture, Tip, Track, Trick, TrickKind, TrickWay, Wave, WaveForm, Way,
    Widget, WorkDraft,
};
pub use data::repositories::{
    DeskRepository, DiagramRepository, FileDeskRepository, FileDiagramRepository,
    FileLogoRepository, FileTables, FileTextureRepository, FileVersions, FileWidgetRepository,
    PackRepository, WidgetRepository,
};
pub use data::services::{
    Aligning, Arrange, Assembler, BakedFilm, Brought, Cells, CellsText, ChipSymbol, Circuit,
    CodeProblem, CodeProblemKind, CodeWord, CodeWords, Combining, CompileProblem,
    CompileProblemKind, Compiled, ConnectorRoute, CubeLook, CubeNews, CubePack, Cue, DEMO_SIZE,
    Devices, DiagramFile, DigitShape, DrawingMaker, DrawingMesh, Drawio, DrawnPicture, Dressed,
    Example, Figure, FilmText, Finding, FindingKind, Fork, Found, Graph, Guide, IdeaSide, Ideas,
    ImageTracer, Lanes, LibraryFile, Line, LinePath, Logic, Logo, LogoPack, MATH_EXAMPLES,
    MATH_SIGNS, MathProblem, Mermaid, Mood, MotionProblem, MotionProblemKind, MotionText,
    NoiseMaker, Outline, PackFile, PackReader, PictureReader, PictureSource, Player, Pools,
    Processor, Prop, PropKind, PulseFinder, Review, STORY_SIZE, Scene, Sections, Seeking, Shot,
    SkinMaker, Snapping, SoundMixer, SoundReader, SvgProblem, SvgReader, SvgWriter, TECHS, Table,
    TechPlaces, Telling, TextKind, TextProblem, TextProblemKind, Token, Tone, ToneMixer, Toward,
    Trace, Traces, TruthTable, Typesetter, UnfoldWords, World, cell_at, circuit, copy_of,
    corner_of, cut, demo, particles, picture_of, piece, scenes, story_place, story_steps, techs,
    unfold,
};
pub use ui::screens::{EditorAction, EditorScreen, LearnAction, LearnScreen};
pub use ui::state::{
    Ago, AnimationEditing, BlocksTable, Camera, CompileStep, Compiling, CopiedLook, CubeBrush,
    CurveEditing, CurveTarget, DeskState, DocumentAction, DocumentState, DraggedPanel, EditorState,
    ExportDesk, ExportKind, ExportOrder, ExportPart, FromText, Gesture, Grip, Held, KnotId,
    KnotPart, Learning, LibraryAction, LibraryNotice, LibraryPage, LibraryState, LiveTable,
    LogoDesk, MathEditing, Moment, NewObject, Notice, Order, PackShelf, PanelGroup, Parade, Piece,
    Recent, RecordDesk, RecordPart, RecordStage, Reel, Reviewer, Seeker, Show, ShowInk, ShowTool,
    SoundRoom, Stage, Studio, StudioTab, SvgEditing, Turning, Versions, VideoDesk, VideoProgress,
    VideoWork, Voice, Voicing, Wanted, Workshop,
};
pub use ui::widgets::{
    DemoPainter, EditorCommand, ExportLooks, FilmCamera, FilmOrder, PhotoCache, StillCamera, about,
};
