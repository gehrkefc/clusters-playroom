/* tslint:disable */
/* eslint-disable */

export class GameEngine {
    free(): void;
    [Symbol.dispose](): void;
    clear_input(): void;
    load_level(level_id: string): void;
    load_plaza(from_world: string): void;
    constructor(canvas_id: string);
    on_key_down(code: string): void;
    on_key_up(code: string): void;
    register_image(key: string, img: HTMLImageElement): void;
    restart_level(): void;
    set_canvas_pixels(w: number, h: number): void;
    set_completed_worlds(completed_csv: string): void;
    set_muted(muted: boolean): void;
    set_saved_stats(coins: number, score: number): void;
    set_upgrades(rapid_fire: boolean, extra_life: boolean, golden_aura: boolean): void;
    tick(dt_ms: number): any;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gameengine_free: (a: number, b: number) => void;
    readonly gameengine_clear_input: (a: number) => void;
    readonly gameengine_load_level: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_load_plaza: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_new: (a: number, b: number) => [number, number, number];
    readonly gameengine_on_key_down: (a: number, b: number, c: number) => void;
    readonly gameengine_on_key_up: (a: number, b: number, c: number) => void;
    readonly gameengine_register_image: (a: number, b: number, c: number, d: any) => void;
    readonly gameengine_restart_level: (a: number) => void;
    readonly gameengine_set_canvas_pixels: (a: number, b: number, c: number) => void;
    readonly gameengine_set_completed_worlds: (a: number, b: number, c: number) => void;
    readonly gameengine_set_muted: (a: number, b: number) => void;
    readonly gameengine_set_saved_stats: (a: number, b: number, c: number) => void;
    readonly gameengine_set_upgrades: (a: number, b: number, c: number, d: number) => void;
    readonly gameengine_tick: (a: number, b: number) => any;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
