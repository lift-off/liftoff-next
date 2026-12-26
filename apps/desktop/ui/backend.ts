import type { HorizontalTail, Section, StabilityLevel, Variant } from "./model.ts";
import type { Texts } from "./texts.ts";

/** A part is missing if it cannot be calculated. `problem` tells why. */
export interface DesignResult {
  overview?: {
    massG: number;
    areaDm2: number;
    aspectRatio: number;
    bestGlideRatio?: {
      value: number;
      /** The airfoil polars do not cover the best point, so the true value may differ. */
      isUncertain: boolean;
    };
  };
  stability?: {
    centersOfGravityMm: Record<StabilityLevel, number>;
    neutralPointMm: number;
  };
  problem?: Problem;
}

export type Problem =
  | "aspectRatioTooLow"
  | "tailTooClose"
  | "unknownAirfoil"
  | "missingAirfoil"
  | "missingWingLoading"
  | "missingLiftCoefficient"
  | "missingStaticMargin"
  | "missingHorizontalTail"
  | "other";

export interface OpenModel {
  id: number;
  name: string;
  variants: Variant[];
  /** Names of the airfoils in the file. */
  airfoils: string[];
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
  | "invalid";

export interface OpenedFiles {
  models: OpenModel[];
  failed: { fileName: string; problem: FileProblem }[];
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
        };
      };
    };
  }
}

const { invoke } = window.__TAURI__.core;
const appWindow = window.__TAURI__.window.getCurrentWindow();

/** All samples, or only the one with the name. */
export const openSamples = (name?: string) => invoke<OpenModel[]>("open_samples", { name });

export const airfoilLibrary = () => invoke<string[]>("airfoil_library");

/** Lets the user choose files. */
export const openFiles = (onlyOld: boolean) => invoke<OpenedFiles>("open_files", { onlyOld });

/** Lets the user choose a folder. `null` means canceled. */
export const findAirfoils = (ids: number[]) => invoke<OpenModel[] | null>("find_airfoils", { ids });

/** Rejects with a `FileProblem`. `null` means canceled. */
export const saveModel = (id: number, variants: Variant[], isCopy: boolean, mayOverwriteChanges: boolean) =>
  invoke<OpenModel | null>("save_model", { id, variants, isCopy, mayOverwriteChanges });

export const closeModel = (id: number) => invoke<void>("close_model", { id });

export const designModel = (id: number, variant: Variant) => invoke<DesignResult>("design_model", { id, variant });

export const suggestedTail = (id: number, variant: Variant) =>
  invoke<HorizontalTail | null>("suggested_tail", { id, variant });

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
