# Class Object Guide

This guide documents the current supported class/domain-object authoring scope.
It is for typed engineering library objects such as buildings, zones, and
constructions. The runtime materializes these objects as immutable values; this
scope does not include mutation, inheritance, or polymorphic dispatch.

## Bundled Building Module

```text
use eng.building
```

This public native module loads the declarations in
`stdlib/eng/building.eng`: `Construction`, `Zone`, `WeatherData`, and
`Building`. The compiler, runtime, LSP, native IDE, and VS Code extension read
the same class contracts. Projects can still declare their own classes without
using this module.

## Class Declarations

```text
class Construction {
    name: String
    u_value: ThermalTransmittance [W/m2/K]
    thickness: Length [m] = 0.2 m
    validate {
        name != ""
        u_value > 0 W/m2/K
    }
}
```

Fields have a name, type, optional display unit, and optional default value.
Fields without defaults are required in object literals.

Supported field type categories:

- built-in scalar/path types such as `String`, `Bool`, `Count`, and `Float`;
- built-in quantity types such as `Length`, `ThermalTransmittance`, and
  `HeatCapacity`;
- another declared class name for nested object references.

## Class Validations

```text
class Zone {
    name: String
    thermal_capacity: HeatCapacity [J/K]
    occupancy: Count = 1
    validate {
        name != ""
        thermal_capacity > 0 J/K
        occupancy >= 0
    }
}
```

Class validation blocks are object invariant checks. The current scope includes
simple field comparisons such as `field > 0 unit`, `field <= 1`, and
`field != ""`. The compiler rejects a statically known failure. A run evaluates
the same comparisons against materialized field values and records `passed`,
`failed`, or `execution_error` runtime evidence.

## Methods And Copy-With

```text
class Building {
    name: String
    zone: Zone
    method summary() -> String = self.name
    method zone_name() -> String = self.zone.name
}

building_summary = building.summary()
building_zone_name = building.zone_name()
```

The current method support covers zero-argument methods that return a
`self.<field>` path. Every intermediate field must have a declared class type;
method calls are type-checked and evaluated through the materialized object
references.

Runtime artifacts expose the evaluated source path as `return_field_path`.
The older required `return_field` member remains as a compatibility alias with
the same value.

```text
better_wall = wall with {
    u_value = 0.25 W/m2/K
}
```

Copy-with creates a new immutable value from an existing materialized object
plus explicit field overrides. The source object is not mutated. Fields omitted
from the copy retain the source value, including values that originally came
from class defaults.

## Object Literals

```text
wall = Construction {
    name = "south_wall"
    u_value = 0.30 W/m2/K
}
```

Object literals are immutable runtime values with type `Object[ClassName]`.
The native path materializes String and Bool literals, compatible numeric
literals and defaults, deterministic numeric bindings, path values, direct
class-member values, and references to previously materialized class objects.
Unsupported value shapes remain visible as `execution_error` runtime evidence;
they are not silently replaced with fixture data.

Nested objects use declared class types:

```text
class Zone {
    name: String
    thermal_capacity: HeatCapacity [J/K]
}

class Building {
    name: String
    zone: Zone
    envelope: Construction
}

office = Zone {
    name = "office"
    thermal_capacity = 120000 J/K
}

building = Building {
    name = "Lab"
    zone = office
    envelope = wall
}
```

## Field Access

```text
wall_u = wall.u_value
zone_name = building.zone.name
zone_summary = building.zone.summary()
typed_zone_name: String = building.zone.name
typed_capacity: HeatCapacity [kJ/K] = building.zone.thermal_capacity
```

Field access is type-checked and reads the materialized object value. Chained
access follows each object-valued field to its referenced runtime object. The
first example becomes a native `ThermalTransmittance [W/m2/K]` scalar that can
be formatted, printed, serialized, and consumed by later supported scalar
expressions; the latter examples return the nested `Zone` values.
An explicit declaration keeps its requested compatible display unit and is
executable through the same native path. If its annotation does not match the
resolved field or method result, the compiler reports the complete RHS instead
of recording a misleading executable alias.

## Static Module Objects

Top-level object literals and copy-with values are immutable values and
cross a static file-import boundary with class declarations:

```text
use "materials.eng"
wall_u = standard_wall.u_value
```

The imported object keeps its original source span, explicit fields, copied
fields, overrides, source-object provenance, class validation results, and
parallel type/hover metadata. Object names share one compilation-wide binding
namespace; a duplicate imported or root name is an error. Arbitrary top-level
`name = expression` executable bindings are still not imported.

The bounded editor recheck may change a final fast binding or compatible
explicit declaration between a scalar field chain and a zero-argument method:

```text
wall_u = standard_wall.conductance()
typed_wall_u: Conductance [W/K] = standard_wall.conductance()
scaled_u = wall_u * 0.5
```

This path first reconstructs and verifies the preserved object metadata, then
reanalyzes the changed member binding and later scalar dependencies. A member
inside a larger expression, an argument-bearing method, an unknown member, or a
non-scalar field uses full analysis.

## Diagnostics

| Diagnostic | Trigger |
|---|---|
| `E-CLASS-OBJECT-001` | Object literal references an unknown class. |
| `E-CLASS-OBJECT-002` | Object field is not attached to an object literal. |
| `E-CLASS-OBJECT-DUPLICATE-001` | Object name conflicts with an earlier imported or root binding. |
| `E-CLASS-FIELD-MISSING-001` | Object omits a required class field. |
| `E-CLASS-FIELD-UNKNOWN-001` | Object sets a field not declared by its class. |
| `E-CLASS-FIELD-TYPE-001` | Field value has an incompatible type or quantity. |
| `E-CLASS-FIELD-TYPE-002` | Class field uses an unknown type. |
| `E-CLASS-FIELD-ACCESS-001` | A class-object field path references an unknown field. |
| `E-CLASS-FIELD-ACCESS-002` | A class-object field path continues through a non-object field. |
| `E-CLASS-MEMBER-TYPE-001` | An explicit declaration annotation is incompatible with its class field or method result. |
| `E-CLASS-VALIDATION-001` | Class validation rule is not a supported comparison. |
| `E-CLASS-VALIDATION-002` | Object literal fails a class validation rule. |
| `E-CLASS-METHOD-SELF-001` | Method return expression cannot resolve `self.<field>`. |
| `E-CLASS-METHOD-RETURN-001` | Method return expression type does not match declaration. |
| `E-CLASS-METHOD-CALL-001` | Method call references an unknown object. |
| `E-CLASS-METHOD-CALL-002` | Method call references an unknown method. |
| `E-CLASS-METHOD-CALL-003` | Method call passes arguments to a zero-argument method. |
| `E-CLASS-METHOD-CALL-004` | A chained method receiver references an unknown field. |
| `E-CLASS-METHOD-CALL-005` | A chained method receiver continues through a non-object field. |
| `E-CLASS-COPY-001` | Copy-with references an unknown source object. |

Diagnostic fixtures live under `examples/diagnostics/error_messages/`:

- `class_missing_field.eng`
- `class_unknown_field.eng`
- `class_field_type_mismatch.eng`
- `class_validation_fail.eng`
- `class_method_return_mismatch.eng`
- `class_method_unknown.eng`
- `class_field_access_unknown.eng`
- `class_field_access_non_object.eng`
- `class_member_annotation_mismatch.eng`
- `class_copy_unknown_source.eng`

## Artifact Surface

`eng check --review` writes class and object information to `review.json`:

```bat
target\debug\eng.exe check examples\official\19_class_object\main.eng --review
```

`eng run --save-artifacts` adds runtime values to `result.engres` and enriches
`review.json`; static declarations remain available in `report_spec.json` and
`report.html`:

```bat
target\debug\eng.exe run examples\official\19_class_object\main.eng --save-artifacts
```

The artifact sections are:

```text
review.json.class_summary
review.json.object_summary
review.json.review_document.symbols[].runtime_result
review.json.review_document.validations[].runtime_result
result.engres.object_store.class_object_count
result.engres.object_store.objects[].class_object
result.engres.typed_payload.class_objects
```

`class_summary` includes validation rules and method declarations.
`object_summary` includes copy-with provenance plus per-object validation
results with left/right values, unit, and static status. The runtime class-object
payload includes actual fields, method results, validation operands/results,
nested object references, a deterministic value hash, and materialization
status.

The native IDE object inspector prefers the runtime payload and shows actual
values, units, copy sources, nested references, method results, and validation
status. The artifact outline and LSP snapshot path expose the static sections,
plus class/object hover and completion metadata. LSP
field completion marks required fields and class defaults, both for `object.`
member completion and for fields inside an object literal or copy-with block.

## Support Boundary

Current:

- parser and AST support for `class` declarations;
- source-backed `use eng.building` definitions for `Construction`, `Zone`,
  `WeatherData`, and `Building`;
- typed fields with default values;
- object literals;
- static import of top-level object literals and copy-with values;
- nested object references;
- native immutable object materialization for the documented value forms;
- direct and chained field/method access typing and runtime values;
- simple class validation blocks with static and runtime results;
- zero-argument `method` declarations returning `self.<field>` paths;
- native evaluation of those method calls;
- immutable copy-with values that preserve the complete source value;
- missing, unknown, and incompatible field diagnostics;
- object-store, result, review, and report artifact sections;
- official example and CLI smoke coverage;
- IDE keyword/snippet completion and artifact-outline visibility;
- LSP class/object hover and field completion metadata with required/default
  marks.

Deferred:

- mutation;
- inheritance;
- method arguments or method bodies beyond `self.<field>` path returns;
- polymorphic/dynamic dispatch;
- class-contained `port`/`connect` declarations and simulation lowering.
