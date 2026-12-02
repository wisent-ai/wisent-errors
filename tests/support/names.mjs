// The product's names and those of the products it relates, read from the
// checkout's wisent-names.json, the file the product's name sync writes. A
// journey that expects a text naming the program, its state directory, an
// environment variable it reads, its site, its unit label or another product
// builds that text from these, so a rename reaches the journeys with no edit.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const record = JSON.parse(readFileSync(fileURLToPath(new URL('../../wisent-names.json', import.meta.url)), 'utf8'));
const own = record.own;

/// The products the record relates, by catalog id (`PRODUCTS.<id>.program`),
/// and the router under its role (`PRODUCTS.router.program`).
export const PRODUCTS = { ...record.products, router: record.products.brama };

/// The product's id in the catalog (`own.id`), the first word of every cause
/// id it declares.
export const ID = own.id;
export const NAME = own.name;
export const PROGRAM = own.program;
export const STATE_DIRECTORY = own.state_directory;
export const ENVIRONMENT_PREFIX = own.environment_prefix;
export const SITE = own.site;
export const ADDRESS = own.address;
export const UNIT_LABEL = own.unit_label;
export const OWNER_REPOSITORY = own.owner_repository;

/// The full name of the environment variable `suffix` names: the prefix
/// followed by `suffix`.
export const variable = (suffix) => `${ENVIRONMENT_PREFIX}${suffix}`;
