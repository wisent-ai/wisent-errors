// Types for `@wisent/errors/testing`, what a product's tests hold its words to.

/** What a template writes where the run, a dependency, the system or the clock says words the test cannot know: at least one character. */
export declare const HOLE: '{hole}';

/** What a template writes where a dependency may or may not put words around the product's own: any run of characters, none at all included. */
export declare const MAYBE: '{maybe}';

/** Whether `said` is `template` whole: each HOLE one or more characters, each MAYBE any run, every other character the text's own, in order, first to last. */
export declare function whole(template: string, said: string): boolean;

/** Throws an AssertionError unless `said` is `template` whole; `shown` says whose text it is. */
export declare function assertWhole(template: string, said: string, shown?: string): void;

/** Whether `said` holds exactly one line `whole` as each of `templates`, in any order, and no other. */
export declare function eachOnce(templates: readonly string[], said: readonly string[]): boolean;

/** `template` with each `{name}` filled from `values`; throws an AssertionError naming a placeholder `values` gives no value for. */
export declare function fill(template: string, values?: Readonly<Record<string, string | number>>): string;

/** `template` with each `{name}` filled from `values`, and every other one `other`. */
export declare function fillWith(template: string, values: Readonly<Record<string, string | number>>, other: string): string;

export type JsonKind = 'null' | 'boolean' | 'number' | 'string' | 'array' | 'object';

/** `value` itself when it is of the JSON `kind`, else a text naming both kinds, so a record compared whole fails there. */
export declare function hole<T>(value: T, kind: JsonKind): T | string;
