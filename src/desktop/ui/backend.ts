import type { HelpTarget } from "./help.ts";
import type { RovingCut, Section, StabilityLevel, Suggestions, Surface, Variant, WingSparCap } from "./model.ts";
import type { Language, Texts } from "./texts.ts";

/** A part is missing if it cannot be calculated. `problem` tells why. */
export interface DesignResult {
  /** The results already count with these. */
  suggestions?: Suggestions;
  overview?: {
    /** Like the next two, missing without a wing loading. */
    massG?: number;
    /** Leaves out the usual mass of such a wing. */
    massWithoutWingG?: number;
    /** A rule of thumb for this wing loading. */
    usualAirfoilThicknessPercent?: number;
    areaDm2: number;
    aspectRatio: number;
    bestGlideRatio?: {
      value: number;
      /** The airfoil polars do not cover the best point, so the true value may differ. */
      isUncertain: boolean;
    };
  };
  details?: Details;
  stability?: Stability;
  performance?: Performance;
  problem?: Problem;
  spar?: Spar;
  sparProblem?: Problem;
}

/** Only the reports show these. All positions and tail sizes assume a straight quarter-chord line. */
export interface Details {
  rootAirfoil: AirfoilResult;
  tipAirfoil: AirfoilResult;
  meanChordMm: number;
  areaBisectingChordMm: number;
  areaBisectingPositionMm: number;
  effectiveTaperRatio: number;
  zeroLiftMomentCoefficient: number;
  faiWingLoadingGPerDm2: number;
  neutralPointMm: number;
  centerOfGravityMm: number;
  staticMarginMm: number;
  recommendedStaticMarginPercent: number;
  tailArmMm: number;
  tailAreaDm2: number;
  tailAreaPercentOfWing: number;
  tailWingspanMm: number;
  tailMeanChordMm: number;
  /** The recommended one, also for a V-tail. */
  verticalTailAreaDm2: number;
  /** The suggested tail, not the entered one. Its sizes above are real. */
  vTail?: VTail;
  horizontalTailVolumeCoefficient: number;
  thiesYawStabilityFactor: number;
}

/** What a V-tail with its real area does. */
export interface VTail {
  openingAngleDegrees: number;
  /** Works as a horizontal tail. */
  horizontalAreaDm2: number;
  /** Works as a vertical tail. */
  verticalAreaDm2: number;
  /** The halves are steeper than the ones that confirmed the formulas in the wind tunnel. */
  isTooSteep: boolean;
}

export interface AirfoilResult {
  name: string;
  zeroLiftAngleDegrees: number;
  zeroLiftMomentCoefficient: number;
}

/** Positions are behind the leading edge of the wing root. */
export interface Stability {
  /** At the entered lift coefficient. */
  centersOfGravityMm: Record<StabilityLevel, number>;
  /** The foremost of the three methods. */
  neutralPointMm: number;
  althausMm: number;
  persekeMm: number;
  schenkMm: number;
  meanAerodynamicChordMm: number;
  tailArmMm: number;
  wingAerodynamicCenterMm: number;
  /** Behind the leading edge of the tail root. */
  tailAerodynamicCenterMm: number;
  tailAreaDm2: number;
  tailAspectRatio: number;
  tailMeanAerodynamicChordMm: number;
  /** Of the tail of the model. */
  vTail?: VTail;
  /** For the entered range of lift coefficients. */
  range: {
    liftCoefficient: number;
    centerOfPressureMm: number;
    centersOfGravityMm: Record<StabilityLevel, number>;
    decalageDegrees?: number;
  }[];
}

export interface Performance {
  /** Empty without polars. */
  points: PerformancePoint[];
  allroundIndex: number;
  thermalIndex: number;
  speedIndex: number;
}

export interface PerformancePoint {
  liftCoefficient: number;
  speedMPerS: number;
  /** At the chord that halves the area. */
  reynolds: number;
  reynoldsAtRoot: number;
  reynoldsAtTip: number;
  profileDragCoefficient: number;
  inducedDragCoefficient: number;
  /** Fuselage, interference and horizontal tail. */
  otherDragCoefficient: number;
  dragCoefficient: number;
  glideRatio: number;
  sinkRateMPerS: number;
  decalageDegrees: number;
  /** Assumes a straight quarter-chord line. */
  centerOfGravityMm: number;
  /** The airfoil polars do not cover this point. */
  isUncertain: boolean;
}

export interface Spar {
  maxLiftN: number;
  stations: SparStation[];
  /** Only for a spar with rovings. */
  rovingBuild?: RovingBuild;
}

/** How far the user has come with laying the rovings. */
export interface RovingBuild {
  /** For one cap of one wing half, the longest first. All four caps need the same. */
  cuts: RovingCut[];
  countPerCap: number;
  caps: CapBuild[];
  /** The model needs other rovings than the user last confirmed. */
  isChanged: boolean;
}

export interface CapBuild {
  cap: WingSparCap;
  /** For each of the cuts, the lengths of the rovings that count for it. */
  laidMm: number[][];
  /** Without the unused ones. */
  laidCount: number;
  /** Too short for what is missing, or more than the cap needs. */
  unusedMm: number[];
  /** For each station of the spar. */
  laidAtStations: number[];
}

export interface SparStation {
  positionMm: number;
  sparWidthMm: number;
  airfoilThicknessMm: number;
  sectionModulusMm3: number;
  shearAreaMm2: number;
  sparCapHeightMm: number;
  shearWebHeightMm: number;
  shearWebThicknessMm: number;
  rovingCount: number;
  bendingMomentNm: number;
  shearForceN: number;
  coreShearCapacityN: number;
  wingJoiner: Record<JoinerMaterial, Rod> & { maxWidthMm: number; maxHeightMm: number };
}

export type StartMode = "glide" | "noseDown";

export interface TestFlightSettings {
  centerOfGravityMm: number;
  /** Without one, the backend takes the fitting one. */
  decalageDegrees?: number;
  massG: number;
  start: StartMode;
}

export interface FlightPoint {
  timeS: number;
  distanceM: number;
  heightM: number;
  /** Nose up is positive. */
  pitchDegrees: number;
  isStalled: boolean;
}

export type Verdict = "unstable" | "divesIn" | "stalls" | "noEquilibrium" | "barelyStable" | "tooFast" | "tooSlow" | "calm" | "recovers";

export interface Flight {
  decalageDegrees: number;
  verdict: Verdict;
  isCrash: boolean;
  staticMarginPercent: number;
  /** The steady glide. Missing if there is none. */
  trim?: { liftCoefficient: number; speedMPerS: number; glideRatio: number; sinkRateMPerS: number };
  points: FlightPoint[];
}

export interface TestFlightResult {
  flight?: Flight;
  /** The same center of gravity with the fitting decalage. */
  fitting?: { decalageDegrees: number; points: FlightPoint[] };
  problem?: Problem;
}

export type JoinerMaterial = "carbon" | "glass" | "steel";

export interface Rod {
  /** Width or diameter. */
  sizeMm?: number;
  fits: boolean;
}

export type Problem = { kind: Exclude<ProblemKind, "sparTooWeak"> } | { kind: "sparTooWeak"; positionMm: number };

export type ProblemKind =
  | "aspectRatioTooLow"
  | "tailTooClose"
  | "unknownAirfoil"
  | "missingAirfoil"
  | "missingWingLoading"
  | "missingLiftCoefficient"
  | "missingStaticMargin"
  | "missingHorizontalTail"
  | "missingAirfoilThickness"
  | "missingSparWidth"
  | "sparTooWeak"
  | "other";

export interface OpenModel {
  id: number;
  name: string;
  description?: string | null;
  /** `null` means: as in the settings. */
  calculationMode: CalculationMode | null;
  variants: Variant[];
  missingAirfoils: string[];
  isSaved: boolean;
  notes: Note[];
}

/** What the user should know after an import. */
export type Note =
  | {
      kind:
        | "variantSkipped"
        | "panelBreakConflict"
        | "panelBreakWithoutSweep"
        | "panelBreakSkipped"
        | "panelBreakOutOfOrder"
        | "tailSkipped";
      variant: string;
    }
  | { kind: "airfoilUnclear"; airfoil: string };

export type FileProblem =
  | "inaccessible"
  | "unreadable"
  | "noWing"
  | "newerVersion"
  | "changedOutside"
  | "openElsewhere"
  | "nameTaken"
  | "noTrash"
  | "airfoilMissing"
  | "sheetingTooThick"
  | "planTooLarge"
  | "invalid";

export type CalculationMode = "modern" | "classic";

export interface Preferences {
  /** `null` means: like the system. */
  language: Language | null;
  /** `null` means: like the system. */
  theme: "paper" | "blueprint" | null;
  /** For models without a mode of their own. */
  calculationMode: CalculationMode;
}

export interface Settings extends Preferences {
  /** Where the file dialogs start. `null` means: where the system suggests. */
  modelFolder: string | null;
  /** Where models go without a dialog. */
  modelTarget: string;
  /** Airfoils that the user imported. */
  airfoilFolder: string;
  isDefaultAirfoilFolder: boolean;
  /** The app for iPhone and iPad has a folder in iCloud Drive, and Liftoff does not use it yet. */
  canShareWithMobile: boolean;
  automaticUpdates: boolean;
  /** The user has left the welcome page. */
  isWelcomed: boolean;
}

export type Assistant = "claude" | "claudeCode" | "chatGpt" | "antigravity" | "geminiCli";

export interface AssistantsView {
  /** False if this Liftoff is not installed, for example if it runs from the disk image. */
  canConnect: boolean;
  /** Outdated: connected with a Liftoff in another place or with another folder of airfoils. */
  assistants: { assistant: Assistant; connection: "notFound" | "notConnected" | "connected" | "outdated" }[];
  /** Outdated: differs from the one of this Liftoff, or an assistant does not have it. */
  skill: "notPossible" | "notInstalled" | "installed" | "outdated";
}

export interface AvailableUpdate {
  version: string;
  currentVersion: string;
  /** Markdown. Can be empty. */
  changes: Record<Language, string>;
}

export type UpdateProblem =
  | { kind: "notInstalled" | "unreachable" | "untrusted" }
  /** The present version is now at `path`. */
  | { kind: "appMoved"; path: string }
  | { kind: "failed"; details: string };

/** What the about window shows about this build. */
export interface About {
  version: string;
  /** Until version 1.0. */
  isBeta: boolean;
  /** Such as `windows`. */
  system: string;
  neuralFoilLicense: string;
  /** THIRD-PARTY.txt. */
  libraries: string;
}

export type Folder = "models" | "airfoils";

export interface FailedFile {
  fileName: string;
  problem: FileProblem;
}

export interface OpenedFiles {
  models: OpenModel[];
  failed: FailedFile[];
}

/** What the user can copy from the old Liftoff. */
export interface OldLiftoff {
  models: OldModel[];
  failed: Pick<FailedFile, "fileName">[];
  /** Shipped or own ones, see `findOldAirfoils`. */
  hasAirfoils: boolean;
}

/** An airfoil of the old Liftoff that the library does not have. */
export interface OldAirfoil {
  name: string;
  /** The library has another airfoil with this name. */
  isChanged: boolean;
}

export interface OldModel {
  name: string;
  /** The first one. */
  variant: Variant;
  variantCount: number;
  missingAirfoils: string[];
  /** The new folder has a model with this name. */
  isPresent: boolean;
  /** Of the first variant, as the old Liftoff calculates. */
  before: KeyFigures;
  now: KeyFigures;
}

export interface KeyFigures {
  safeCenterOfGravityMm?: number;
  bestGlideRatio?: number;
  /** Why a figure is missing. */
  problem?: Problem;
}

export interface CopiedFiles extends OpenedFiles {
  /** Positions of the models that could not be copied. */
  failedModels: number[];
  /** Names in the library. */
  airfoils: string[];
}

/** A file in the folder for models, or one that the user worked on in another place. */
export interface OwnModel {
  path: string;
  name: string;
  /** Only the name. `null` for a model that is directly in the folder for models. */
  folder: string | null;
  /** `null` if the model is not open. */
  documentId: number | null;
  /** `null` if the file cannot be read. */
  preview: { variant: Variant; suggestions: Suggestions; variantCount: number } | null;
}

export interface AirfoilImport {
  imported: string[];
  alreadyThere: string[];
  /** The library has another airfoil with this name. */
  nameTaken: string[];
  outlineUnclear: string[];
  /** File names. */
  failed: string[];
}

/** From a Wing Designer file. */
export interface ImportedShape {
  variant: Variant;
  /** Not taken over. */
  unknownAirfoils: string[];
}

export interface ThicknessRange {
  minPercent: number | undefined;
  maxPercent: number | undefined;
}

export interface AirfoilSearch {
  /** Including the ones that are not in `hits`. */
  total: number;
  /** Nothing matches the text. The hits only begin alike. */
  isSimilar: boolean;
  hits: AirfoilHit[];
}

interface AirfoilShape {
  name: string;
  /** With the chord 1, from the trailing edge over the upper side. */
  outline: [number, number][];
  thicknessPercent?: number;
  /** The outline is probably damaged. */
  outlineUnclear: boolean;
}

export interface AirfoilHit extends AirfoilShape {
  isInModel: boolean;
  /** Imported by the user. */
  isOwn: boolean;
}

export interface AirfoilDetails extends AirfoilShape {
  description?: string;
  source?: string;
  /** Created, imported or changed by the user, who can delete it. */
  isOwn: boolean;
  camberPercent?: number;
  /** Liftoff cannot calculate a model with this outline. */
  isUnusable: boolean;
  /** Sorted by Reynolds number. */
  polars: PolarCurve[];
}

/** As in the file. Fields that the UI does not know stay. */
export interface Airfoil {
  description?: string;
  /** With the chord 1, from the trailing edge over the upper side. */
  coordinates: [number, number][];
  /** Missing if there are none. */
  polars?: Polar[];
}

export interface Polar {
  reynolds: number;
  /** Program that computed the polar. */
  method?: string;
  confidence?: number;
  points: [liftCoefficient: number, dragCoefficient: number][];
}

export interface PolarCurve {
  reynolds: number;
  /** At the chord that was asked for. */
  speedMPerS: number;
  method?: string;
  /** The airfoil analysis had a low confidence. */
  isUnreliable: boolean;
  points: [liftCoefficient: number, dragCoefficient: number][];
}

interface CloseRequest {
  preventDefault(): void;
}

declare global {
  interface Window {
    __TAURI__: {
      core: { invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> };
      event: { listen<T>(event: string, handler: (event: { payload: T }) => void): Promise<() => void> };
      window: {
        getCurrentWindow(): {
          onCloseRequested(handler: (request: CloseRequest) => void): Promise<() => void>;
          destroy(): Promise<void>;
          show(): Promise<void>;
          setFocus(): Promise<void>;
          close(): Promise<void>;
        };
      };
    };
  }
}

const { invoke } = window.__TAURI__.core;
const appWindow = window.__TAURI__.window.getCurrentWindow();

/** All samples, or only the one with the name. */
export const openSamples = (name?: string) => invoke<OpenModel[]>("open_samples", { name });

/** With only a few inputs. The backend suggests the rest. */
export const createModel = (name: string) => invoke<OpenModel>("create_model", { name });

/** Copies the values of `source`. Without it, the variant starts like a new model. */
export const createVariant = (name: string, source: Variant | undefined) =>
  invoke<Variant>("create_variant", { name, source: source ?? null });

/** Without a mode, the one from the settings counts. */
export const describeModel = (id: number, description: string, calculationMode: CalculationMode | null) =>
  invoke<void>("describe_model", { id, description, calculationMode });

/** An empty text finds all airfoils. Without a model `id`, only the library counts. */
export const searchAirfoils = (id: number | undefined, variants: Variant[], text: string, thickness: ThicknessRange) =>
  invoke<AirfoilSearch | null>("search_airfoils", { id, variants, text, thickness });

/** Lets the user choose files or a folder. `null` means canceled. Rejects with a `FileProblem`. */
export const importAirfoils = (fromFolder: boolean) => invoke<AirfoilImport | null>("import_airfoils", { fromFolder });

export const loadAirfoil = (id: number | undefined, name: string) => invoke<Airfoil | null>("load_airfoil", { id, name });

/** A usual outline to begin with. */
export const newAirfoil = () => invoke<Airfoil>("new_airfoil");

/** Gives true if the open model has this airfoil and so changed too. Rejects with a `FileProblem`. */
export const saveAirfoil = (id: number | undefined, name: string, airfoil: Airfoil, isNew: boolean) =>
  invoke<boolean>("save_airfoil", { id, name, airfoil, isNew });

/** Moves the airfoil to the trash. The models `users` keep a copy. Gives true if `undoDelete` can bring it back. Rejects with a `FileProblem`. */
export const deleteAirfoil = (name: string, users: number[]) => invoke<boolean>("delete_airfoil", { name, users });

/** The polars of an outline that is not saved yet. Empty without a useful result. */
export const analyzeOutline = (coordinates: Airfoil["coordinates"]) => invoke<Polar[]>("analyze_outline", { coordinates });

/** Lets the user choose a file with coordinates or with polars. `null` means canceled. Rejects with a `FileProblem`. */
export const readAirfoilFile = (hasPolars: boolean) => invoke<Airfoil | null>("read_airfoil_file", { hasPolars });

/** Asks for the place. Gives false if the user cancels. Rejects with a `FileProblem`. */
export const exportAirfoil = (id: number | undefined, name: string) => invoke<boolean>("export_airfoil", { id, name });

/** For an airfoil without polars. Gives false without a useful result. Rejects with a `FileProblem`. */
export const computePolars = (id: number | undefined, name: string) => invoke<boolean>("compute_polars", { id, name });

/** The models after a change of the airfoil library. */
export const reloadModels = (ids: number[]) => invoke<OpenModel[]>("reload_models", { ids });

export const loadAbout = () => invoke<About>("about");

export const loadSettings = () => invoke<Settings>("settings");

/** Rejects with a `FileProblem`, like all changes of the settings. */
export const changePreferences = (preferences: Preferences) => invoke<void>("change_preferences", { preferences });

/** Lets the user choose a folder. */
export const chooseFolder = (folder: Folder) => invoke<void>("choose_folder", { folder });

export const resetFolder = (folder: Folder) => invoke<void>("reset_folder", { folder });

/** Keeps models and airfoils where the app for iPhone and iPad keeps them. */
export const shareWithMobile = () => invoke<void>("share_with_mobile");

/** Shows the folder in the file manager of the system. */
export const showAirfoilFolder = () => invoke<void>("show_airfoil_folder");

export const loadAssistants = () => invoke<AssistantsView>("assistants");

/** Also renews an outdated connection. Rejects with a `FileProblem`, like the next three. */
export const connectAssistant = (assistant: Assistant) => invoke<void>("connect_assistant", { assistant });

export const disconnectAssistant = (assistant: Assistant) => invoke<void>("disconnect_assistant", { assistant });

/** Replaces an older one. */
export const installSkill = () => invoke<void>("install_skill");

export const removeSkill = () => invoke<void>("remove_skill");

/** True once for each new skill, if the user has another one installed. */
export const shouldOfferSkill = () => invoke<boolean>("should_offer_skill");

/** Every window hears of every change. */
export const onSettings = (handler: (settings: Settings) => void) =>
  window.__TAURI__.event.listen<Settings>("settings", (event) => handler(event.payload));

export const showWindow = (window: "about" | "settings", title: string) => invoke<void>("show_window", { window, title });

/** Opens the help window at this place or brings it to the front. */
export const showHelp = (target: HelpTarget, title: string) => invoke<void>("show_help", { target, title });

/** Tells an open help window which page belongs to the new view. */
export const followInHelp = (target: HelpTarget) => invoke<void>("follow_in_help", { target });

/** What the help window has to show when it opens. */
export const helpTarget = () => invoke<HelpTarget>("help_target");

export const onHelp = (handler: (request: { target: HelpTarget; isFollowing: boolean }) => void) =>
  window.__TAURI__.event.listen<{ target: HelpTarget; isFollowing: boolean }>("help", (event) => handler(event.payload));

/** Opens the browser for `https:` and the mail program for `mailto:`. */
export const openLink = (url: string) => invoke<void>("open_link", { url });

/** Asks GitHub if the user has not turned this off. `null` if there is nothing to tell. */
export const automaticUpdate = () => invoke<AvailableUpdate | null>("automatic_update");

/** `null` if the app is up to date. Rejects with an `UpdateProblem`, like the next two. */
export const findUpdate = () => invoke<AvailableUpdate | null>("find_update");

export const downloadUpdate = () => invoke<void>("download_update");

/** Ends the app, so nothing may be unsaved. */
export const installUpdate = () => invoke<void>("install_update");

export const skipUpdate = (version: string) => invoke<void>("skip_update", { version });

export const setAutomaticUpdates = (isOn: boolean) => invoke<void>("set_automatic_updates", { isOn });

/** `null` if the size is unknown. */
export const onUpdateProgress = (handler: (percent: number | null) => void) =>
  window.__TAURI__.event.listen<number | null>("update-progress", (event) => handler(event.payload));

/** The chord is for the speeds of the polars. `null` if nobody has the airfoil. */
export const airfoilDetails = (id: number | undefined, name: string, chordMm: number) =>
  invoke<AirfoilDetails | null>("airfoil_details", { id, name, chordMm });

/** Lets the user choose files. */
export const openFiles = () => invoke<OpenedFiles>("open_files");

/** `null` if there is nothing to copy on this computer. `ownVersion` marks the name of a changed airfoil. */
export const findOldLiftoff = () => invoke<OldLiftoff | null>("find_old_liftoff");

/** Lets the user choose a folder. `null` means canceled. */
export const chooseOldLiftoff = () => invoke<OldLiftoff | null>("choose_old_liftoff");

/** The own airfoils of the last found or chosen files. Can take a while. */
export const findOldAirfoils = (ownVersion: string) => invoke<OldAirfoil[]>("find_old_airfoils", { ownVersion });

/** `models` are positions in the last list. Rejects with a `FileProblem`. */
export const copyOldLiftoff = (models: number[], withAirfoils: boolean, ownVersion: string) =>
  invoke<CopiedFiles>("copy_old_liftoff", { models, withAirfoils, ownVersion });

/** The welcome page does not appear again by itself. */
export const endWelcome = () => invoke<void>("end_welcome");

/** Without the open models. The last one comes first. */
/** The last used ones come first. */
export const ownModels = () => invoke<OwnModel[]>("own_models");

export const openOwnModel = (path: string) => invoke<OpenedFiles>("open_own_model", { path });

/** The files that the user double-clicked. */
export const openRequested = () => invoke<OpenedFiles>("open_requested");

/** What other devices or programs changed. `ids` are open models without unsaved changes. */
export const readOutsideChanges = (ids: number[]) =>
  invoke<{ models: OpenModel[]; isLibraryChanged: boolean }>("read_outside_changes", { ids });

/** There is something for `openRequested`. */
export const onOpenRequested = (handler: () => void) => window.__TAURI__.event.listen("open-requested", handler);

/** Lets the user choose a folder. `null` means canceled. */
export const findAirfoils = (ids: number[]) => invoke<OpenModel[] | null>("find_airfoils", { ids });

/** Rejects with a `FileProblem`. `null` means canceled. */
export const saveModel = (id: number, name: string, variants: Variant[], isCopy: boolean, mayOverwriteChanges: boolean) =>
  invoke<OpenModel | null>("save_model", { id, name, variants, isCopy, mayOverwriteChanges });

export const closeModel = (id: number) => invoke<void>("close_model", { id });

/** Gives the saved copy, which is open then. Rejects with a `FileProblem`. */
export const copyModel = (id: number, name: string, variants: Variant[]) => invoke<OpenModel>("copy_model", { id, name, variants });

/** For a model that is not open. Moves the file to the trash. Gives true if `undoDelete` can bring it back. Rejects with a `FileProblem`. */
export const deleteOwnModel = (path: string) => invoke<boolean>("delete_own_model", { path });

/** Also moves the file to the trash, if there is one. Gives true if `undoDelete` can bring it back. Rejects with a `FileProblem`. */
export const deleteModel = (id: number) => invoke<boolean>("delete_model", { id });

/** Brings back the file that was deleted last. Never replaces another file. Rejects with a `FileProblem`. */
export const undoDelete = () => invoke<void>("undo_delete");

/** Shows the file of a saved model in the file manager. Rejects with a `FileProblem`. */
export const showModelFile = (id: number) => invoke<void>("show_model_file", { id });

/** Lets the user choose the file. `null` means canceled. Rejects with a `FileProblem`. */
export const importFromWingDesigner = (id: number, variant: Variant, surface: Surface) =>
  invoke<ImportedShape | null>("import_from_wing_designer", { id, variant, surface });

/** Asks for the place. Gives false if the user cancels. Rejects with a `FileProblem`. */
export const exportToWingDesigner = (variant: Variant, surface: Surface, fileName: string) =>
  invoke<boolean>("export_to_wing_designer", { variant, surface, fileName });

/** One large page, A4 sheets to glue, templates of the ribs, or a file for CAD programs. */
export type PlanFormat = "page" | "sheets" | "airfoilTemplates" | "dxf";

export interface PlanRequest {
  format: PlanFormat;
  /** The ribs get smaller by this on all sides. */
  sheetingMm: number;
  /** Of the texts in the plan. */
  language: Language;
  modelName: string;
  /** Without the extension. */
  fileName: string;
}

/** Asks for the place. Gives false if the user cancels. Rejects with a `FileProblem`. */
export const savePlan = (id: number, variant: Variant, plan: PlanRequest) => invoke<boolean>("save_plan", { id, variant, plan });

export const designModel = (id: number, variant: Variant) => invoke<DesignResult>("design_model", { id, variant });

export const testFlight = (id: number, variant: Variant, settings: TestFlightSettings) =>
  invoke<TestFlightResult>("test_flight", { id, variant, settings });

/** The points with the chord 1. `null` if nobody has the airfoil. */
export const airfoilOutline = (id: number, name: string) =>
  invoke<[number, number][] | null>("airfoil_outline", { id, name });

export const insertPanelBreak = (sections: Section[], positionMm: number) =>
  invoke<Section[] | null>("insert_panel_break", { sections, positionMm });

export const setMenu = (labels: Texts["menu"]) => invoke<void>("set_menu", { labels });

export const onMenu = (handler: (id: string) => void) =>
  window.__TAURI__.event.listen<string>("menu", (event) => handler(event.payload));

/** The window stays open until `closeWindow`. */
export const onCloseRequested = (handler: () => void) =>
  appWindow.onCloseRequested((request) => {
    request.preventDefault();
    handler();
  });

export const closeWindow = () => appWindow.destroy();

export const closeSmallWindow = () => appWindow.close();

export async function revealSmallWindow(): Promise<void> {
  await appWindow.show();
  await appWindow.setFocus();
}
