import type { Section, StabilityLevel, Variant } from "./model.ts";
import type { Texts } from "./texts.ts";

export interface DesignResult {
  centersOfGravityMm: Record<StabilityLevel, number>;
  neutralPointMm: number;
  massG: number;
  areaDm2: number;
  aspectRatio: number;
  bestGlideRatio?: {
    value: number;
    /** The airfoil polars do not cover the best point, so the true value may differ. */
    isUncertain: boolean;
  };
}

/** Why there is no result. */
export type Problem = "aspectRatioTooLow" | "tailTooClose" | "other";

export interface SampleModel {
  name: string;
  variant: Variant;
}

declare global {
  interface Window {
    __TAURI__: {
      core: { invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> };
      event: { listen<T>(event: string, handler: (event: { payload: T }) => void): Promise<() => void> };
    };
  }
}

const { invoke } = window.__TAURI__.core;

export const sampleModels = () => invoke<SampleModel[]>("sample_models");

export const designModel = (variant: Variant) => invoke<DesignResult>("design_model", { variant });

export const insertPanelBreak = (sections: Section[], positionMm: number) =>
  invoke<Section[] | null>("insert_panel_break", { sections, positionMm });

export const setMenu = (labels: Texts["menu"]) => invoke<void>("set_menu", { labels });

export const onMenu = (handler: (id: string) => void) =>
  window.__TAURI__.event.listen<string>("menu", (event) => handler(event.payload));
