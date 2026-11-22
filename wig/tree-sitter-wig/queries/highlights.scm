(identifier) @variable

(type_identifier) @type

(parameters
  (identifier) @variable.parameter)

(value_definition
  name: (identifier) @function)

(function_definition
  name: (identifier) @function)

(call
  function: (identifier) @function.call)

(field
  name: (identifier) @property)

(string) @string

(number) @number

(color) @constant

(comment) @comment @spell

[
  "def"
  "fn"
  "let"
  "in"
] @keyword

[
  "="
  "=>"
  "->"
  ":"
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
