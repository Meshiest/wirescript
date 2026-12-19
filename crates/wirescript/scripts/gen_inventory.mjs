#!/usr/bin/env node
// Regenerate wirescript-ir/data/logic_gate_inventory.simple.json — the gate catalog the
// compiler bakes in via include_str! — from the in-game inventory dump.
//
// Sources (merge):
//   1. data/inventory_dump.ndjson  — the rich Lua dump (lua/inventory_dump.lua
//      in brickadia-zoo): brick/component metadata, display names, categories, and
//      per-port UE property types + display names. This is the primary source.
//   2. the existing simple.json    — preserves hand-curated wire-port types
//      (int/float/exec/varRef/...) that the dump can't express, since every
//      wire-value port reports merely as `StructProperty`.
//
// Merge policy per port:
//   * curated non-`any` type from the existing simple.json always wins (keeps
//     the precise wire-graph typing the dump lacks);
//   * otherwise a concrete UE scalar type from the dump is used (this enriches
//     physical-brick props that used to be `any`);
//   * otherwise a name/heuristic fallback (exec/varRef/index/object/...).
//
// kind/family are derived from the class name; for classes already present in
// the existing simple.json the curated family is reused (no regressions). The
// script is idempotent: re-running against its own output is a no-op.
//
//   node scripts/gen_inventory.mjs            # regenerate in place
//   node scripts/gen_inventory.mjs --check    # don't write; report diff only
import { readFileSync } from "node:fs";
import { writeOrCheck } from "./lib.mjs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const HERE = dirname(fileURLToPath(import.meta.url));
const DATA = join(HERE, "..", "data");
const NDJSON = join(DATA, "inventory_dump.ndjson");
// The inventory belongs to the backend crate; the raw dump stays here.
const OUT = join(HERE, "..", "..", "wirescript-ir", "data", "logic_gate_inventory.simple.json");

const checkOnly = process.argv.includes("--check");

// ---------------------------------------------------------------------------
// Type mapping
// ---------------------------------------------------------------------------

// UE property type -> simple scalar type (null = not a concrete scalar).
function ueScalar(ue) {
  switch (ue) {
    case "BoolProperty":
      return "bool";
    case "FloatProperty":
    case "DoubleProperty":
      return "float";
    case "IntProperty":
    case "Int64Property":
    case "ByteProperty":
    case "EnumProperty":
      return "int";
    case "StrProperty":
    case "NameProperty":
    case "TextProperty":
      return "string";
    default:
      return null; // StructProperty / Object / Class / WeakObject
  }
}

// Struct name (the dump's `structType` for a StructProperty port) -> simple type. Only
// structs with a fixed meaning; WireValue / BCSComponentHandle / control structs stay to
// the curated type or the name heuristic.
const STRUCT_TYPE = {
  BrickHandle: "brick",
  LinearColor: "color",
  Color: "color",
  Vector: "vector",
  Vector3f: "vector",
  Rotator: "rotator",
  Rotator3f: "rotator",
  WireGraphExec: "exec",
  WireGraphString: "string",
};

// Index-ish wire ports the dump reports as opaque variants but are really ints.
const INT_PORT_NAMES = new Set([
  "Index", "IndexA", "IndexB", "Start", "Count", "Size", "Length", "Capacity",
]);

// Name/heuristic fallback for ports the dump leaves as StructProperty / object.
function heuristicType(name, displayName, ue) {
  if (name === "Exec" || name === "ExecOut" || /^Exec/.test(name)) return "exec";
  if (name === "ArrayVarRef" || name.endsWith("ArrayVarRef")) return "arrayVarRef";
  if (name.endsWith("VarRef")) return "varRef";
  if (INT_PORT_NAMES.has(name)) return "int";
  if (/^b[A-Z]/.test(name)) return "bool";
  if (ue === "WeakObjectProperty") {
    if (/Character/.test(name)) return "character";
    if (/Controller/.test(name)) return "controller";
    return "entity";
  }
  return "any";
}

// Composite kind from the set of `.sub` suffixes under a struct port.
function compositeKind(subs) {
  const s = new Set(subs);
  const eq = (...keys) => keys.length === s.size && keys.every((k) => s.has(k));
  if (eq("X", "Y", "Z")) return "vector";
  if (eq("X", "Y")) return "vector"; // Vector2D (screen-space layout ports)
  if (eq("Pitch", "Yaw", "Roll")) return "rotator";
  if (eq("R", "G", "B", "A")) return "color";
  return "struct";
}

const COMPOSITE_TYPE = { vector: "vector", rotator: "rotator", color: "color", struct: "any" };

// ---------------------------------------------------------------------------
// kind / family derivation
// ---------------------------------------------------------------------------

// null = the class name doesn't say; callers fall back to the curated kind.
function deriveKind(cls) {
  if (/Pseudo/.test(cls)) return "pseudo";
  if (/_Expr_/.test(cls)) return "expr";
  if (/_Exec_/.test(cls)) return "exec";
  if (/_Event_/.test(cls)) return "event";
  if (/_Fake_/.test(cls)) return "fake";
  if (/_Internal_|^Component_Internal/.test(cls)) return "internal";
  return null;
}

function deriveFamily(cls) {
  // Exec gates: family is the subsystem segment, e.g. _Exec_Entity_* -> Entity.
  let m = cls.match(/_Exec_([A-Za-z0-9]+)_/);
  if (m) return m[1];
  m = cls.match(/_Event_([A-Za-z0-9]+)/);
  if (m) return m[1];
  m = cls.match(/_Expr_([A-Za-z0-9]+)/);
  if (m) {
    const x = m[1];
    if (x.startsWith("Math")) return "Math";
    if (x.startsWith("Compare") || x === "NearlyEqual") return "Compare";
    if (x.startsWith("String")) return "String";
    if (x.startsWith("Logical")) return "Logical";
    if (x.startsWith("Bitwise")) return "Bitwise";
    if (x === "MakeVector" || x === "SplitVector") return x;
    if (x === "MakeColor" || x === "SplitColor") return x;
    if (x.startsWith("Vec")) return "Vec";
    if (/^(Select|Swap|EdgeDetector|Branch)$/.test(x)) return x;
    return x;
  }
  m = cls.match(/_(CharacterZoneEvent|ZoneEvent)_/);
  if (m) return m[1];
  m = cls.match(/_Internal_([A-Za-z0-9]+)/);
  if (m) return m[1];
  // Plain gate names (the former pseudo gates), e.g. BrickComponentType_Tween -> Tween.
  m = cls.match(/^BrickComponentType_([A-Za-z0-9]+)$/);
  if (m) return m[1];
  return "";
}

// ---------------------------------------------------------------------------
// Port building
// ---------------------------------------------------------------------------

// Turn a {portName: {type, tooltip, displayName}} dict into the simple port
// list: collapse `name.sub` composites, resolve types via the merge policy.
function buildPorts(portDict, curatedByName) {
  // Group composite sub-ports under their parent.
  const subgroups = new Map(); // parent -> Set(suffix)
  for (const pn of Object.keys(portDict)) {
    if (pn.includes(".")) {
      const [base, sub] = [pn.slice(0, pn.indexOf(".")), pn.slice(pn.indexOf(".") + 1)];
      if (!subgroups.has(base)) subgroups.set(base, new Set());
      subgroups.get(base).add(sub.split(".")[0]);
    }
  }

  const out = [];
  for (const [name, meta] of Object.entries(portDict)) {
    if (name.includes(".")) continue; // sub-port, folded into its parent
    const curated = curatedByName.get(name);
    const ue = meta.type;
    const displayName = meta.displayName || curated?.displayName || name;
    const tooltip = (meta.tooltip && meta.tooltip.length ? meta.tooltip : curated?.tooltip) || "";

    let type;
    let composite = null;
    if (subgroups.has(name)) {
      const subs = [...subgroups.get(name)].sort();
      const kind = compositeKind(subs);
      type = COMPOSITE_TYPE[kind];
      composite = { kind, subPorts: subs };
      // Prefer a genuinely-curated composite shape (a concrete, non-`any` type)
      // over the dump-derived one. A stale auto-`any` curated value does NOT win,
      // so newly-recognized shapes (e.g. Vector2D X,Y ports) take effect.
      if (curated?.composite && curated.type && curated.type !== "any") {
        composite = curated.composite;
        type = curated.type;
      }
    } else {
      const curatedType = curated?.type;
      const scalar = ueScalar(ue);
      if (curatedType && curatedType !== "any") {
        type = curatedType; // curated precision wins
      } else if (scalar) {
        type = scalar; // enrich from the dump's concrete UE type
      } else if (name === "Definition" && meta.structType === "BCSComponentHandle") {
        type = "functionRef"; // Function Definition's output and Function Call's input
      } else if (STRUCT_TYPE[meta.structType]) {
        type = STRUCT_TYPE[meta.structType]; // a StructProperty the dump names (BrickHandle, ...)
      } else {
        type = heuristicType(name, displayName, ue);
      }
      composite = curated?.composite ?? null;
    }

    out.push({ name, displayName, tooltip, type, composite });
  }
  out.sort((a, b) => a.name.localeCompare(b.name));
  return out;
}

// Config (settings-menu) properties: fields the game exposes on a gate that
// aren't wire pins. Map the raw FProperty class to a simple type category.
function configType(ue) {
  if (ue === "EnumProperty") return "enum";
  const scalar = ueScalar(ue);
  if (scalar) return scalar; // bool / int / float / string
  switch (ue) {
    case "StructProperty":
      return "struct";
    case "ArrayProperty":
    case "SetProperty":
      return "array";
    case "ObjectProperty":
    case "ClassProperty":
    case "WeakObjectProperty":
      return "object";
    default:
      return "any";
  }
}

function buildConfig(dict) {
  return Object.entries(dict)
    .filter(([name]) => !name.includes(".")) // skip composite sub-fields
    .map(([name, meta]) => ({
      name,
      displayName: meta.displayName || name,
      type: configType(meta.type),
    }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

// Size variants of a ProceduralGateBrick (brickAsset PB_Gate_*). The brick is placed as a
// PROCEDURAL brick whose size is one variant's halfSize (no other size is accepted); each
// size exposes a different set of PHYSICAL ports, smallest first. Ports not listed for a
// variant are still logical ports of the component (reachable through the omniport).
function buildVariants(variants, comp) {
  const ins = new Set(Object.keys(comp.wireInputPorts ?? {}));
  const outs = new Set(Object.keys(comp.wireOutputPorts ?? {}));
  return variants.map((v) => {
    const names = (v.physicalPorts ?? []).map((p) => p.name);
    return {
      halfSize: { X: v.halfSize?.X ?? 0, Y: v.halfSize?.Y ?? 0, Z: v.halfSize?.Z ?? 0 },
      inputs: names.filter((n) => ins.has(n)),
      outputs: names.filter((n) => outs.has(n)),
    };
  });
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

function loadNdjson(path) {
  const recs = [];
  for (const line of readFileSync(path, "utf8").split(/\r?\n/)) {
    if (line.trim().length) recs.push(JSON.parse(line));
  }
  // de-dupe by assetName, last write wins (matches merge_dump.mjs)
  const byName = new Map();
  for (const r of recs) byName.set(r.assetName, r);
  return [...byName.values()];
}

const existing = JSON.parse(readFileSync(OUT, "utf8"));
const existingByClass = new Map(existing.entries.map((e) => [e.component.class, e]));

const records = loadNdjson(NDJSON);

const entries = [];
for (const r of records) {
  const comp = r.components?.[0];
  if (!comp) continue;
  const cls = comp.componentType;
  const cur = existingByClass.get(cls);
  const curIn = new Map((cur?.component.inputs ?? []).map((p) => [p.name, p]));
  const curOut = new Map((cur?.component.outputs ?? []).map((p) => [p.name, p]));

  entries.push({
    brickAsset: r.assetName,
    brickDisplayName: r.brickDisplayName ?? "",
    brickSummary: r.brickSummary ?? "",
    halfSize: { X: r.halfSize?.X ?? 0, Y: r.halfSize?.Y ?? 0, Z: r.halfSize?.Z ?? 0 },
    component: {
      class: cls,
      displayName: comp.componentDisplayName ?? "",
      description: comp.componentDescription ?? "",
      searchTags: comp.componentSearchTags ?? "",
      // The game's own grouping, and whether a player can add the component
      // with the applicator (CDO bPlayerSpawnable). Together they give the set
      // the component gates' Component Type dropdown offers.
      ...(comp.componentCategory ? { category: comp.componentCategory } : {}),
      ...(comp.bPlayerSpawnable ? { playerSpawnable: true } : {}),
      kind: deriveKind(cls) ?? cur?.component.kind ?? "?",
      // Reuse curated family for known classes; derive for new ones.
      family: cur ? cur.component.family : deriveFamily(cls),
      inputs: buildPorts(comp.wireInputPorts ?? {}, curIn),
      outputs: buildPorts(comp.wireOutputPorts ?? {}, curOut),
      config: buildConfig(comp.configProperties ?? {}),
    },
    ...(r.gateVariants ? { variants: buildVariants(r.gateVariants, comp) } : {}),
  });
}
// Carry over curated entries whose class is absent from this dump snapshot.
// The compiler references some gates (e.g. Gamemode_EndRound) that a given
// components save may not contain; dropping them would break those builtins.
const dumpedClasses = new Set(entries.map((e) => e.component.class));
const carried = [];
for (const e of existing.entries) {
  const cls = e.component.class;
  if (dumpedClasses.has(cls)) continue;
  entries.push(e);
  carried.push(cls);
}

// Total, locale-independent ordering. Sorting on brickAsset alone leaves ties
// (one brick hosting several components, and the shared standalone placeholder)
// to fall back on insertion order -- i.e. the dump's Lua iteration order, which
// shifts between runs. That churned ~1700 lines of this tracked file per regen and
// buried real changes, so tiebreak on the component class.
const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
entries.sort(
  (a, b) => cmp(a.brickAsset, b.brickAsset) || cmp(a.component.class, b.component.class),
);

const out = { entries, typeGlossary: existing.typeGlossary ?? {} };

// --- diff summary vs current file -------------------------------------------
const newByClass = new Map(entries.map((e) => [e.component.class, e]));
const added = [...newByClass.keys()].filter((c) => !existingByClass.has(c));
const removed = [...existingByClass.keys()].filter((c) => !newByClass.has(c));
let typeChanges = 0;
for (const [cls, e] of newByClass) {
  const cur = existingByClass.get(cls);
  if (!cur) continue;
  const curp = new Map([...cur.component.inputs, ...cur.component.outputs].map((p) => [p.name, p.type]));
  for (const p of [...e.component.inputs, ...e.component.outputs]) {
    if (curp.has(p.name) && curp.get(p.name) !== p.type) typeChanges++;
  }
}

console.log(`entries: ${existing.entries.length} -> ${entries.length}`);
console.log(`new classes: ${added.length}, removed: ${removed.length}, port type changes: ${typeChanges}`);
if (added.length) console.log(`  new: ${added.map((c) => c.replace("BrickComponentType_", "")).join(", ")}`);
if (removed.length) console.log(`  removed: ${removed.map((c) => c.replace("BrickComponentType_", "")).join(", ")}`);
if (carried.length) console.log(`  carried over (absent from dump, kept from curated): ${carried.map((c) => c.replace("BrickComponentType_", "")).join(", ")}`);

if (!writeOrCheck(OUT, JSON.stringify(out, null, 2) + "\n", { check: checkOnly, what: "logic_gate_inventory.simple.json", fix: `node scripts/gen_inventory.mjs` })) {
  process.exit(1);
}
console.log(checkOnly ? `${OUT} is up to date` : `wrote ${OUT}`);
