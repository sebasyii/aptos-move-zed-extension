; Identifiers (fallback)
(identifier) @variable

; SCREAMING_CASE identifiers are constants
((identifier) @constant
  (#match? @constant "^_*[A-Z][A-Z\\d_]*$"))

; Module qualifiers in paths: `std::vector::foo`
(name_access_chain
  (identifier) @module
  .
  (identifier))

; Types
(primitive_type) @type.builtin

(apply_type
  (name_access_chain
    (identifier) @type .))

(struct_declaration
  name: (identifier) @type)

(enum_declaration
  name: (identifier) @type)

(enum_variant
  name: (identifier) @variant)

(type_parameter
  name: (identifier) @type)

(pack_expression
  type: (name_access_chain
    (identifier) @type .))

(struct_pattern
  (name_access_chain
    (identifier) @type .))

(acquires_clause
  (name_access_chain
    (identifier) @type .))

; Abilities: `has key, store` / `T: copy + drop`
(ability) @type.interface

; Modules and addresses
(module_declaration
  name: (identifier) @module)

(module_identity
  address: (identifier) @module
  module: (identifier) @module)

(address_block
  address: (identifier) @module)

(friend_declaration
  (name_access_chain
    (identifier) @module))

(numerical_address) @number

(address_literal) @constant

; Constants
(constant_declaration
  name: (identifier) @constant)

; Functions
(function_declaration
  name: (identifier) @function.definition)

(usual_spec_function
  name: (identifier) @function.definition)

(native_spec_function
  name: (identifier) @function.definition)

(uninterpreted_spec_function
  name: (identifier) @function.definition)

(spec_function_shorthand
  name: (identifier) @function.definition)

(call_expression
  function: (name_access_chain
    (identifier) @function .))

(macro_call_expression
  macro: (macro_identifier) @function.special)

; Fields and method calls
(field_declaration
  name: (identifier) @property)

(field_initializer
  field: (identifier) @property)

(field_pattern
  field: (identifier) @property)

(bind_field
  field: (identifier) @property)

(dot_expression
  field: (identifier) @property)

(dot_expression
  field: (identifier) @function.method
  arguments: (_))

; Labels: `'outer: loop { ... break 'outer }`
(label_name) @label

; Literals
(num_literal) @number

(bool_literal) @boolean

(byte_string_literal) @string

(hex_string_literal) @string

; Comments
(line_comment) @comment

(block_comment) @comment

((line_comment) @comment.doc
  (#match? @comment.doc "^///"))

((block_comment) @comment.doc
  (#match? @comment.doc "^/\\*\\*"))

; Attributes: #[test], #[view], ...
(attributes
  "#" @attribute)

(attribute
  (name_access_chain
    (identifier) @attribute))

; Modifier keywords parsed as named nodes
(entry_modifier) @keyword

(inline_modifier) @keyword

; Declaration keywords
[
  "module"
  "script"
  "fun"
  "struct"
  "enum"
  "const"
  "let"
  "use"
  "friend"
  "native"
  "public"
  "package"
  "address"
  "has"
  "acquires"
  "phantom"
] @keyword

; Expression keywords
[
  "as"
  "is"
  "in"
  "move"
  "exists"
] @keyword

(copy_expression
  "copy" @keyword)

; Control flow
[
  "if"
  "else"
  "while"
  "loop"
  "for"
  "match"
  "break"
  "continue"
  "return"
  "abort"
] @keyword.control

; Spec language keywords
[
  "spec"
  "schema"
  "pragma"
  "invariant"
  "requires"
  "ensures"
  "aborts_if"
  "aborts_with"
  "succeeds_if"
  "decreases"
  "emits"
  "apply"
  "to"
  "except"
  "internal"
  "global"
  "local"
  "include"
  "axiom"
  "assume"
  "assert"
  "modifies"
  "reads"
  "writes"
  "pure"
  "define"
  "update"
  "pack"
  "unpack"
  "forall"
  "choose"
  "min"
  "where"
  "with"
  "post"
] @keyword

; Operators
[
  "!"
  "!="
  "%"
  "%="
  "&"
  "&&"
  "&="
  "&mut"
  "*"
  "*="
  "+"
  "+="
  "-"
  "-="
  ".."
  "/"
  "/="
  "<"
  "<<"
  "<<="
  "<="
  "<==>"
  "="
  "=="
  "==>"
  "=>"
  ">"
  ">="
  ">>"
  ">>="
  "^"
  "^="
  "@"
  "|"
  "|="
  "||"
] @operator

; Punctuation
[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

(type_arguments
  [
    "<"
    ">"
  ] @punctuation.bracket)

(type_parameters
  [
    "<"
    ">"
  ] @punctuation.bracket)

[
  ","
  ";"
  ":"
  "::"
] @punctuation.delimiter
