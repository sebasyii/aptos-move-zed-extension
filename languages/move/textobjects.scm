; functions
(function_declaration
  body: (block
    "{"
    (_)* @function.inside
    "}")) @function.around

(usual_spec_function
  body: (block
    "{"
    (_)* @function.inside
    "}")) @function.around

; classes
(struct_declaration
  fields: (struct_fields
    "{"
    [
      (_)
      ","?
    ]* @class.inside
    "}")) @class.around

(enum_declaration
  "{"
  [
    (enum_variant)
    ","?
  ]* @class.inside
  "}") @class.around

(module_declaration
  body: (module_body
    "{"
    (_)* @class.inside
    "}")) @class.around

; comments
(line_comment)+ @comment.around

(block_comment) @comment.around
