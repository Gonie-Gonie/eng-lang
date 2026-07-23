# Official 19 Class Object

Supported native immutable class-object workflow for engineering library
objects.

This example shows:

- `use eng.building` loading the bundled native `Construction`, `Zone`,
  `WeatherData`, and `Building` class declarations.
- Typed fields and default field values, including
  `Construction.u_value: ThermalTransmittance [W/m2/K]`.
- Class `validate` blocks for simple object invariants.
- Native zero-argument methods such as `building.summary()`.
- Object literals such as `wall = Construction { ... }`.
- Immutable copy-with values such as `better_wall = wall with { ... }`.
- Required field checking for fields without defaults.
- Nested object fields, where `Building.zone` references a `Zone` object and
  `Building.envelope` references a `Construction` object.
- A `WeatherData` value that carries a data-source contract without reading the
  named file.
- Executed field access such as `wall.u_value`, which produces a native
  `ThermalTransmittance [W/m2/K]` scalar.
- Executed method access such as `building.summary()`, which produces `"Lab"`.
- Chained native access through object-valued fields: `building.zone.name` and
  `building.zone.summary()` both resolve and execute against the referenced
  `Zone` value.
- Actual runtime fields, nested references, copy provenance, method values,
  validation results, and value hashes in `result.engres` and Runtime Review,
  with the same values visible in the IDE object inspector.

Current support boundary:

- class/object parsing, object literal diagnostics, immutable native values,
  simple runtime validation rules, `self.<field>` method returns through nested
  object-valued fields, copy-with, chained field and zero-argument method access,
  result/review evidence, and IDE value inspection are supported for this scope;
- method arguments, broader method bodies, inheritance, mutation, polymorphic
  dispatch, and simulation lowering are deferred;
- classes are ordinary typed engineering objects, not replacements for
  `system`, `component`, `schema`, or `domain`.

Useful commands:

```bat
target\debug\eng.exe check examples\official\19_class_object\main.eng --review
target\debug\eng.exe run examples\official\19_class_object\main.eng --save-artifacts
```
