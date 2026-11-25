/// <reference types="tree-sitter-cli/dsl" />

const comma = (rule) => seq(rule, repeat(seq(",", rule)), optional(","));

module.exports = grammar({
  name: "wig",

  extras: ($) => [/\s/, $.comment, $.block_comment],

  word: ($) => $.identifier,

  rules: {
    source_file: ($) => repeat($._declaration),

    _declaration: ($) => choice($.signature, $.equation),

    signature: ($) =>
      seq("let", field("name", $.identifier), "::", field("type", $._type)),

    equation: ($) =>
      seq(
        "let",
        field("name", $.identifier),
        field("parameters", repeat($._pattern)),
        "=",
        field("body", $._expression),
      ),

    _pattern: ($) => choice($.identifier, $.field_pattern),

    field_pattern: ($) => seq("{", comma($.identifier), "}"),

    _type: ($) =>
      choice(
        $.type_identifier,
        $.function_type,
        $.list_type,
        $.record_type,
        $.parenthesized_type,
      ),

    function_type: ($) => prec.right(seq($._type, "->", $._type)),

    list_type: ($) => seq("[", $._type, "]"),

    record_type: ($) => seq("{", optional(comma($.type_field)), "}"),

    parenthesized_type: ($) => seq("(", $._type, ")"),

    type_field: ($) =>
      seq(
        field("name", $.identifier),
        "::",
        field("type", $._type),
        optional(seq("=", field("default", $._expression))),
      ),

    _expression: ($) =>
      choice($._operand, $.binary_expression, $.let_expression),

    _operand: ($) => choice($._atom, $.application, $.unary_expression),

    binary_expression: ($) =>
      choice(
        prec.left(1, seq($._expression, choice("+", "-"), $._expression)),
        prec.left(2, seq($._expression, choice("*", "/"), $._expression)),
      ),

    unary_expression: ($) => prec(3, seq("-", $._operand)),

    application: ($) =>
      prec.left(4, seq(field("function", $._atom), repeat1($._atom))),

    let_expression: ($) =>
      seq(
        "let",
        field("name", $.identifier),
        "=",
        field("value", $._expression),
        "in",
        field("body", $._expression),
      ),

    _atom: ($) =>
      choice(
        $.field_access,
        $.identifier,
        $.number,
        $.string,
        $.colour,
        $.record,
        $.list,
        $.parenthesized,
      ),

    field_access: ($) =>
      prec.left(seq(field("record", $._atom), ".", field("name", $.identifier))),

    record: ($) => seq("{", optional(comma($.field)), "}"),

    field: ($) =>
      seq(
        field("name", $.identifier),
        optional(seq("=", field("value", $._expression))),
      ),

    list: ($) => seq("[", optional(comma($._expression)), "]"),

    parenthesized: ($) => seq("(", $._expression, ")"),

    identifier: ($) => /[a-z_][A-Za-z0-9_]*/,

    type_identifier: ($) => /[A-Z][A-Za-z0-9_]*/,

    number: ($) => /\d+(\.\d+)?/,

    string: ($) => seq('"', repeat(choice(/[^"\\]+/, /\\./)), '"'),

    colour: ($) => /#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3})/,

    comment: ($) => token(seq("--", /.*/)),

    block_comment: ($) =>
      token(
        prec(
          1,
          seq(
            "--[[",
            repeat(choice(/[^\]]/, /\][^\]]/, /\]\][^-]/, /\]\]-[^-]/)),
            "]]--",
          ),
        ),
      ),
  },
});
