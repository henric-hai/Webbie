/* tslint:disable */
/* eslint-disable */

export enum Cell {
    Empty = 0,
    Snake = 1,
    Food = 2,
    Head = 3,
    Bomb = 4,
}

export enum Direction {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

export class Game {
    free(): void;
    [Symbol.dispose](): void;
    cells_ptr(): number;
    direction_val(): number;
    explode_x(): number;
    explode_y(): number;
    head_x(): number;
    head_y(): number;
    height(): number;
    is_game_over(): boolean;
    constructor(seed: number);
    reset(seed: number): void;
    score(): number;
    set_direction(dir: Direction): void;
    snake_len(): number;
    snake_x(idx: number): number;
    snake_y(idx: number): number;
    tick(): boolean;
    was_bomb(): boolean;
    width(): number;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_game_free: (a: number, b: number) => void;
    readonly game_cells_ptr: (a: number) => number;
    readonly game_direction_val: (a: number) => number;
    readonly game_explode_x: (a: number) => number;
    readonly game_explode_y: (a: number) => number;
    readonly game_head_x: (a: number) => number;
    readonly game_head_y: (a: number) => number;
    readonly game_height: (a: number) => number;
    readonly game_is_game_over: (a: number) => number;
    readonly game_new: (a: number) => number;
    readonly game_reset: (a: number, b: number) => void;
    readonly game_score: (a: number) => number;
    readonly game_set_direction: (a: number, b: number) => void;
    readonly game_snake_len: (a: number) => number;
    readonly game_snake_x: (a: number, b: number) => number;
    readonly game_snake_y: (a: number, b: number) => number;
    readonly game_tick: (a: number) => number;
    readonly game_was_bomb: (a: number) => number;
    readonly game_width: (a: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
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
