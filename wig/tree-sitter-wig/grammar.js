/// <reference types="tree-sitter-cli/dsl" />

module.exports = grammar({
  name: "wig",

  extras: ($) => [/\s/, $.comment],

  word: ($) => $.identifier,

  rules: {
    source_file: ($) => repeat($._definition),

    _definition: ($) => choice($.value_definition, $.function_definition),

    value_definition: ($) =>
      seq(
        "def",
        field("name", $.identifier),
        optional(seq(":", field("type", $._type))),
        "=",
        field("body", $._expression),
      ),

    function_definition: ($) =>
      seq(
        "fn",
        field("name", $.identifier),
        optional(seq(":", field("type", $._type))),
        "=",
        field("parameters", $.parameters),
        "=>",
        field("body", $._expression),
      ),

    parameters: ($) => seq($.identifier, repeat(seq(",", $.identifier))),

    _type: ($) =>
      choice($.type_identifier, $.function_type, $.list_type, $.tuple_type),

    function_type: ($) => prec.right(seq($._type, "->", $._type)),

    list_type: ($) => seq("[", $._type, "]"),

    tuple_type: ($) => seq("(", $._type, repeat1(seq(",", $._type)), ")"),

    _expression: ($) =>
      choice(
        $.identifier,
        $.number,
        $.string,
        $.color,
        $.record,
        $.list,
        $.tuple,
        $.call,
        $.pipe,
        $.let_expression,
        $.parenthesized,
      ),

    call: ($) =>
      prec(
        2,
        choice(
          seq(field("function", $._expression), field("arguments", $.arguments)),
          seq(field("function", $.identifier), field("arguments", $.record)),
        ),
      ),

    arguments: ($) =>
      seq(
        "(",
        optional(
          seq($._expression, repeat(seq(",", $._expression)), optional(",")),
        ),
        ")",
      ),

    pipe: ($) => prec.left(1, seq($._expression, "->", $._expression)),

    let_expression: ($) =>
      seq(
        "let",
        field("name", $.identifier),
        "=",
        field("value", $._expression),
        "in",
        field("body", $._expression),
      ),

    record: ($) =>
      seq(
        "{",
        optional(seq($.field, repeat(seq(",", $.field)), optional(","))),
        "}",
      ),

    field: ($) =>
      seq(field("name", $.identifier), "=", field("value", $._expression)),

    list: ($) =>
      seq(
        "[",
        optional(
          seq($._expression, repeat(seq(",", $._expression)), optional(",")),
        ),
        "]",
      ),

    tuple: ($) =>
      seq(
        "(",
        $._expression,
        repeat1(seq(",", $._expression)),
        optional(","),
        ")",
      ),

    parenthesized: ($) => seq("(", $._expression, ")"),

    identifier: ($) => /[a-z_][A-Za-z0-9_]*/,

    type_identifier: ($) => /[A-Z][A-Za-z0-9_]*/,

    number: ($) => /\d+(\.\d+)?/,

    string: ($) => seq('"', repeat(choice(/[^"\\]+/, /\\./)), '"'),

    color: ($) => /#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3})/,

    comment: ($) => token(seq("--", /.*/)),
  },
});
