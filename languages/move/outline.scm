(attributes) @annotation

(line_comment) @annotation

(module_declaration
  "module" @context
  name: (_) @name) @item

(struct_declaration
  "public"? @context
  "native"? @context
  "struct" @context
  name: (identifier) @name) @item

(enum_declaration
  "public"? @context
  "enum" @context
  name: (identifier) @name) @item

(enum_variant
  name: (identifier) @name) @item

(constant_declaration
  "const" @context
  name: (identifier) @name) @item

(function_declaration
  "public"? @context
  (entry_modifier)? @context
  (inline_modifier)? @context
  "native"? @context
  "fun" @context
  name: (identifier) @name) @item

(spec_block
  "spec" @context
  target: (identifier)? @name) @item

(usual_spec_function
  "fun" @context
  name: (identifier) @name) @item

(native_spec_function
  "native" @context
  "fun" @context
  name: (identifier) @name) @item

(spec_function_shorthand
  name: (identifier) @name) @item

(field_declaration
  name: (identifier) @name) @item
