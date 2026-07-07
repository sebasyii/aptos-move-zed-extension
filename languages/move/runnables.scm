; Functions annotated with #[test]
(
  (function_declaration
    (attributes
      (attribute
        (name_access_chain
          (identifier) @_attribute)))
    name: (identifier) @run
    (#eq? @_attribute "test"))
  (#set! tag move-test)
)
