(identifier) @variable

(type_identifier) @type

(signature
  name: (identifier) @function)

(equation
  name: (identifier) @function)

(equation
  parameters: (identifier) @variable.parameter)

(field_pattern
  (identifier) @variable.parameter)

(type_field
  name: (identifier) @property)

(application
  function: (identifier) @function.call)

(field
  name: (identifier) @property)

(field_access
  name: (identifier) @property)

(string) @string

(number) @number

(colour) @constant

(comment) @comment @spell

(block_comment) @comment @spell

[
  "let"
  "in"
] @keyword

[
  "="
  "::"
  "->"
  "."
  "+"
  "-"
  "*"
  "/"
] @operator

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

"," @punctuation.delimiter
