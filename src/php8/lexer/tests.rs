use super::Lexer;
use crate::ast::Arena;
use crate::errors::Error;
use crate::position::Position;
use crate::token::{Token, TokenId};
use crate::version::Version;

fn ch(c: u8) -> TokenId {
    TokenId::char(c)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn ids_and_eof<'a>(
    arena: &'a Arena,
    src: &'a [u8],
    version: Version,
) -> (Vec<TokenId>, &'a Token<'a>) {
    let mut lexer = Lexer::new(arena, src, version);
    let mut ids = Vec::new();
    loop {
        let tkn = lexer.lex();
        if tkn.id.0 == 0 {
            return (ids, tkn);
        }
        ids.push(tkn.id);
    }
}

fn lex_all<'a>(arena: &'a Arena, src: &'a [u8], version: Version) -> Vec<&'a Token<'a>> {
    let mut lexer = Lexer::new(arena, src, version);
    let mut tokens = Vec::new();
    loop {
        let tkn = lexer.lex();
        if tkn.id.0 == 0 {
            return tokens;
        }
        tokens.push(tkn);
    }
}

fn ids(src: &[u8], version: Version) -> Vec<TokenId> {
    let arena = Arena::new();
    lex_all(&arena, src, version).iter().map(|t| t.id).collect()
}

fn values(src: &[u8], version: Version) -> Vec<String> {
    let arena = Arena::new();
    lex_all(&arena, src, version)
        .iter()
        .map(|t| text(t.bytes()))
        .collect()
}

fn ff_values(tkn: &Token) -> Vec<String> {
    tkn.free_floating
        .into_iter()
        .flatten()
        .map(|t| text(t.bytes()))
        .collect()
}

fn free_floating<'a>(tkn: &Token<'a>) -> Vec<Token<'a>> {
    let mut tokens = tkn.free_floating.unwrap_or_default().to_vec();
    for t in &mut tokens {
        t.position = None;
    }
    tokens
}

fn tk(id: TokenId, value: &'static [u8]) -> Token<'static> {
    Token {
        id,
        value: Some(value),
        position: None,
        free_floating: None,
    }
}

#[test]
fn tokens() {
    let src = b"inline html -\x20
\t\t<? ?>
\t\t<?= ?>
\t\t<?php

\t\tabstract
\t\tarray
\t\tas
\t\tbreak
\t\tcallable
\t\tcase
\t\tcatch
\t\tclass
\t\tclone
\t\tconst
\t\tcontinue
\t\tdeclare
\t\tdefault
\t\tdo
\t\techo
\t\telse
\t\telseif
\t\tempty
\t\tenddeclare
\t\tendfor
\t\tendforeach
\t\tendif
\t\tendswitch
\t\tendwhile
\t\teval
\t\texit
\t\textends
\t\tfinal
\t\tfinally
\t\tfor
\t\tforeach
\t\tfunction
\t\tcfunction
\t\tglobal
\t\tgoto
\t\tif
\t\tisset
\t\timplements
\t\tinstanceof
\t\tinsteadof
\t\tinterface
\t\tlist
\t\tnamespace
\t\tprivate
\t\tpublic
\t\tprint
\t\tprotected
\t\treturn
\t\tstatic
\t\tswitch
\t\tthrow
\t\ttrait
\t\ttry
\t\tunset
\t\tuse
\t\tvar
\t\twhile
\t\tyield \t\r
 from
\t\tyield
\t\tinclude
\t\tinclude_once
\t\trequire
\t\trequire_once

\t\t__CLASS__
\t\t__DIR__
\t\t__FILE__
\t\t__FUNCTION__
\t\t__LINE__
\t\t__NAMESPACE__
\t\t__METHOD__
\t\t__TRAIT__
\t\t__halt_compiler

\t\tnew
\t\tand
\t\tor
\t\txor

\t\t\\
\t\t...
\t\t::
\t\t&&
\t\t||
\t\t&=
\t\t|=
\t\t.=
\t\t*=
\t\t**=
\t\t/=
\t\t+=
\t\t-=
\t\t^=
\t\t%=
\t\t--
\t\t++
\t\t=>
\t\t<=>
\t\t!=
\t\t<>
\t\t!==
\t\t==
\t\t===
\t\t<<=
\t\t>>=
\t\t>=
\t\t<=
\t\t**
\t\t<<
\t\t>>
\t\t??

\t\t#  inline comment
\t\t// inline comment

\t\t/*
\t\t\tmultiline comment
\t\t*/

\t\t/**
\t\t * PHP Doc comment
\t\t */

\t\t;
\t\t:
\t\t,
\t\t.
\t\t[
\t\t]
\t\t(
\t\t)
\t\t|
\t\t/
\t\t^
\t\t&
\t\t+
\t\t-
\t\t*
\t\t=
\t\t%
\t\t!
\t\t~
\t\t$
\t\t<
\t\t>
\t\t?
\t\t@
\t\t{
\t\t}

\t\t$var
\t\tstr

\t\t-> \t\r
 ->prop

\t\t( array )
\t\t( bool )
\t\t( boolean )
\t\t( double )
\t\t( float )
\t\t( int )
\t\t( integer )
\t\t( object )
\t\t( string )
\t\t( binary )
\t\t( unset )

\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_INLINE_HTML,
            ch(b';'),
            TokenId::T_INLINE_HTML,
            TokenId::T_ECHO,
            ch(b';'),
            TokenId::T_INLINE_HTML,
            TokenId::T_ABSTRACT,
            TokenId::T_ARRAY,
            TokenId::T_AS,
            TokenId::T_BREAK,
            TokenId::T_CALLABLE,
            TokenId::T_CASE,
            TokenId::T_CATCH,
            TokenId::T_CLASS,
            TokenId::T_CLONE,
            TokenId::T_CONST,
            TokenId::T_CONTINUE,
            TokenId::T_DECLARE,
            TokenId::T_DEFAULT,
            TokenId::T_DO,
            TokenId::T_ECHO,
            TokenId::T_ELSE,
            TokenId::T_ELSEIF,
            TokenId::T_EMPTY,
            TokenId::T_ENDDECLARE,
            TokenId::T_ENDFOR,
            TokenId::T_ENDFOREACH,
            TokenId::T_ENDIF,
            TokenId::T_ENDSWITCH,
            TokenId::T_ENDWHILE,
            TokenId::T_EVAL,
            TokenId::T_EXIT,
            TokenId::T_EXTENDS,
            TokenId::T_FINAL,
            TokenId::T_FINALLY,
            TokenId::T_FOR,
            TokenId::T_FOREACH,
            TokenId::T_FUNCTION,
            TokenId::T_FUNCTION,
            TokenId::T_GLOBAL,
            TokenId::T_GOTO,
            TokenId::T_IF,
            TokenId::T_ISSET,
            TokenId::T_IMPLEMENTS,
            TokenId::T_INSTANCEOF,
            TokenId::T_INSTEADOF,
            TokenId::T_INTERFACE,
            TokenId::T_LIST,
            TokenId::T_NAMESPACE,
            TokenId::T_PRIVATE,
            TokenId::T_PUBLIC,
            TokenId::T_PRINT,
            TokenId::T_PROTECTED,
            TokenId::T_RETURN,
            TokenId::T_STATIC,
            TokenId::T_SWITCH,
            TokenId::T_THROW,
            TokenId::T_TRAIT,
            TokenId::T_TRY,
            TokenId::T_UNSET,
            TokenId::T_USE,
            TokenId::T_VAR,
            TokenId::T_WHILE,
            TokenId::T_YIELD_FROM,
            TokenId::T_YIELD,
            TokenId::T_INCLUDE,
            TokenId::T_INCLUDE_ONCE,
            TokenId::T_REQUIRE,
            TokenId::T_REQUIRE_ONCE,
            TokenId::T_CLASS_C,
            TokenId::T_DIR,
            TokenId::T_FILE,
            TokenId::T_FUNC_C,
            TokenId::T_LINE,
            TokenId::T_NS_C,
            TokenId::T_METHOD_C,
            TokenId::T_TRAIT_C,
            TokenId::T_HALT_COMPILER,
            TokenId::T_NEW,
            TokenId::T_LOGICAL_AND,
            TokenId::T_LOGICAL_OR,
            TokenId::T_LOGICAL_XOR,
            TokenId::T_NS_SEPARATOR,
            TokenId::T_ELLIPSIS,
            TokenId::T_PAAMAYIM_NEKUDOTAYIM,
            TokenId::T_BOOLEAN_AND,
            TokenId::T_BOOLEAN_OR,
            TokenId::T_AND_EQUAL,
            TokenId::T_OR_EQUAL,
            TokenId::T_CONCAT_EQUAL,
            TokenId::T_MUL_EQUAL,
            TokenId::T_POW_EQUAL,
            TokenId::T_DIV_EQUAL,
            TokenId::T_PLUS_EQUAL,
            TokenId::T_MINUS_EQUAL,
            TokenId::T_XOR_EQUAL,
            TokenId::T_MOD_EQUAL,
            TokenId::T_DEC,
            TokenId::T_INC,
            TokenId::T_DOUBLE_ARROW,
            TokenId::T_SPACESHIP,
            TokenId::T_IS_NOT_EQUAL,
            TokenId::T_IS_NOT_EQUAL,
            TokenId::T_IS_NOT_IDENTICAL,
            TokenId::T_IS_EQUAL,
            TokenId::T_IS_IDENTICAL,
            TokenId::T_SL_EQUAL,
            TokenId::T_SR_EQUAL,
            TokenId::T_IS_GREATER_OR_EQUAL,
            TokenId::T_IS_SMALLER_OR_EQUAL,
            TokenId::T_POW,
            TokenId::T_SL,
            TokenId::T_SR,
            TokenId::T_COALESCE,
            ch(b';'),
            ch(b':'),
            ch(b','),
            ch(b'.'),
            ch(b'['),
            ch(b']'),
            ch(b'('),
            ch(b')'),
            ch(b'|'),
            ch(b'/'),
            ch(b'^'),
            ch(b'&'),
            ch(b'+'),
            ch(b'-'),
            ch(b'*'),
            ch(b'='),
            ch(b'%'),
            ch(b'!'),
            ch(b'~'),
            ch(b'$'),
            ch(b'<'),
            ch(b'>'),
            ch(b'?'),
            ch(b'@'),
            ch(b'{'),
            ch(b'}'),
            TokenId::T_VARIABLE,
            TokenId::T_STRING,
            TokenId::T_OBJECT_OPERATOR,
            TokenId::T_OBJECT_OPERATOR,
            TokenId::T_STRING,
            TokenId::T_ARRAY_CAST,
            TokenId::T_BOOL_CAST,
            TokenId::T_BOOL_CAST,
            TokenId::T_DOUBLE_CAST,
            TokenId::T_DOUBLE_CAST,
            TokenId::T_INT_CAST,
            TokenId::T_INT_CAST,
            TokenId::T_OBJECT_CAST,
            TokenId::T_STRING_CAST,
            TokenId::T_STRING_CAST,
            TokenId::T_UNSET_CAST
        ]
    );
}

#[test]
fn shebang() {
    let arena = Arena::new();
    let tkn = Lexer::new(
        &arena,
        b"#!/usr/bin/env php
<?php
0.1
",
        Version::new(7, 4),
    )
    .lex();
    assert_eq!(tkn.id, TokenId::T_DNUMBER);
    assert_eq!(ff_values(tkn), ["#!/usr/bin/env php\n", "<?php", "\n"]);
}

#[test]
fn open_tag_at_end() {
    let arena = Arena::new();
    let (ids, last) = ids_and_eof(&arena, b"<?php echo 1 ?><?php", Version::new(8, 0));
    assert_eq!(ids, [TokenId::T_ECHO, TokenId::T_LNUMBER, ch(b';')]);
    let ff = last.free_floating.unwrap();
    assert_eq!(ff[0].id, TokenId::T_OPEN_TAG);
    assert_eq!(ff[0].bytes(), b"<?php");
}

#[test]
fn short_open_tag_before_name() {
    let arena = Arena::new();
    let tkn = Lexer::new(&arena, b"<?phpinfo();", Version::new(8, 0)).lex();
    assert_eq!(tkn.id, TokenId::T_STRING);
    assert_eq!(tkn.bytes(), b"phpinfo");
    assert_eq!(tkn.free_floating.unwrap()[0].bytes(), b"<?");
}

#[test]
fn shebang_html() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"#!/usr/bin/env php
<br/><?php
0.1
",
        Version::new(7, 4),
    );
    let tkn = lexer.lex();
    assert_eq!(tkn.id, TokenId::T_INLINE_HTML);
    assert_eq!(
        tkn.free_floating.unwrap()[0].bytes(),
        b"#!/usr/bin/env php\n"
    );
    assert_eq!(lexer.lex().id, TokenId::T_DNUMBER);
}

#[test]
fn number_tokens() {
    let src = b"<?php
\t\t0.1
\t\t.1
\t\t1e10
\t\t.1e10

\t\t0b01111111_11111111_11111111_11111111_11111111_11111111_11111111_11111111
\t\t0b10111111_11111111_11111111_11111111_11111111_11111111_11111111_11111111

\t\t0x0_7FFF_FFFF_FFFF_FFFF
\t\t0x8111_1111_1111_1111

\t\t92233_72036_85477_5807
\t\t0_77777_77777_77777_77777_7

\t\t92233_72036_85477_5808
\t\t0_77777_77777_77777_77777_70
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_DNUMBER,
            TokenId::T_DNUMBER,
            TokenId::T_DNUMBER,
            TokenId::T_DNUMBER,
            TokenId::T_LNUMBER,
            TokenId::T_DNUMBER,
            TokenId::T_LNUMBER,
            TokenId::T_DNUMBER,
            TokenId::T_LNUMBER,
            TokenId::T_LNUMBER,
            TokenId::T_DNUMBER,
            TokenId::T_DNUMBER
        ]
    );
}

#[test]
fn explicit_octal_tokens() {
    let src = b"<?php
\t\t0o777
\t\t0O17
\t\t0o7_7

\t\t0o77777_77777_77777_77777_70
\t";
    assert_eq!(
        ids(src, Version::new(8, 1)),
        [
            TokenId::T_LNUMBER,
            TokenId::T_LNUMBER,
            TokenId::T_LNUMBER,
            TokenId::T_DNUMBER
        ]
    );
}

#[test]
fn constant_strings() {
    let src = b"<?
\t\t'str'
\t\t'\\''
\t\t'\\\\'

\t\tb\"str\"
\t\t\"\\\"\"
\t\t\"\\\\\"

\t\t\"\\$var\"
\t\t\"$4\"
\t\t\"$\"
\t\t\"$\\\\\"

\t\t\"{\"
\t\t\"{a\"
\t\t\"\\{$\"
\t\t\"{\\\"\"
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING
        ]
    );
}

#[test]
fn single_quote_string_tokens() {
    let src = b"<?php
\t\t'str $var str'
\t\t
\t\t'\\''
\t\t
\t\t'\\'
\t\t'
\t\t
\t\t'\\
\t\t\\''
\t\t
\t\t'\\\\'
\t\t
\t\t'\\\\
\t\t'

\t\t'\\\t
\t\t\\''
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            TokenId::T_CONSTANT_ENCAPSED_STRING
        ]
    );
}

#[test]
fn teplate_string_tokens() {
    let src = b"<?php
\t\t\"foo $a\"

\t\t\"foo $a{$b}\"

\t\t\"test $var {$var} ${var_name} {s $ \\$a \"
\t\t
\t\t\"{$var}\"
\t\t
\t\t\"$foo/\"
\t\t\"$foo/100;\"

\t\t\"$/$foo\"
\t\t\"$0$foo\"

\t\t\"$foo$\"
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'"'),
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            ch(b'"'),
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_DOLLAR_OPEN_CURLY_BRACES,
            TokenId::T_STRING_VARNAME,
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'"'),
            ch(b'"'),
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            ch(b'"'),
            ch(b'"'),
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'"'),
            ch(b'"'),
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'"'),
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'"'),
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'"'),
            ch(b'"'),
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'"')
        ]
    );
}

#[test]
fn backquote_string_tokens() {
    let src = b"<?php
\t\t`foo $a`
\t\t`foo $a{$b}`

\t\t`test $var {$var} ${var_name} {s $ \\$a `
\t\t
\t\t`{$var}`
\t\t`$foo/`
\t\t`$foo/100`
\t\t`$/$foo`
\t\t`$0$foo`
\t\t`$foo$`
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            ch(b'`'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'`'),
            ch(b'`'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            ch(b'`'),
            ch(b'`'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_DOLLAR_OPEN_CURLY_BRACES,
            TokenId::T_STRING_VARNAME,
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'`'),
            ch(b'`'),
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            ch(b'`'),
            ch(b'`'),
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'`'),
            ch(b'`'),
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'`'),
            ch(b'`'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'`'),
            ch(b'`'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'`'),
            ch(b'`'),
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'`')
        ]
    );
}

#[test]
fn here_doc_tokens() {
    let src = b"<?php
\t<<<CAT
\ttest
CAT;

\t<<<'CAT'
\ttest
CAT;

\t<<<\"CAT\"
\t$var->prop
\t$var[1]
\t$var[0x1]
\t$var[0b1]
\t$var[var_name]
\t$var[$var]

\t{$var}
\t${var_name}
\t{s $ \\$a\x20
CAT;
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';'),
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';'),
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_OBJECT_OPERATOR,
            TokenId::T_STRING,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'['),
            TokenId::T_NUM_STRING,
            ch(b']'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'['),
            TokenId::T_NUM_STRING,
            ch(b']'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'['),
            TokenId::T_NUM_STRING,
            ch(b']'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'['),
            TokenId::T_STRING,
            ch(b']'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'['),
            TokenId::T_VARIABLE,
            ch(b']'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_DOLLAR_OPEN_CURLY_BRACES,
            TokenId::T_STRING_VARNAME,
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';')
        ]
    );
}

#[test]
fn here_doc_tokens_2() {
    let src = b"<?php
\t<<<CAT
$foo/
CAT;

\t<<<CAT
$foo/100
CAT;

\t<<<CAT
$/$foo
CAT;

\t<<<CAT
$0$foo
CAT;

\t<<<CAT
$foo$bar\\
CAT
";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_START_HEREDOC,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';'),
            TokenId::T_START_HEREDOC,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';'),
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';'),
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';'),
            TokenId::T_START_HEREDOC,
            TokenId::T_VARIABLE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC
        ]
    );
}

#[test]
fn here_doc_tokens_3() {
    let src = b"<?php

\t<<<\"CAT\"
\\\\{$a['b']}
CAT;
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_CURLY_OPEN,
            TokenId::T_VARIABLE,
            ch(b'['),
            TokenId::T_CONSTANT_ENCAPSED_STRING,
            ch(b']'),
            ch(b'}'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';')
        ]
    );
}

#[test]
fn here_doc_tokens_73() {
    let src = b"<?php
\t<<<\"CAT\"
\t\ttext
\tCAT, $b";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b','),
            TokenId::T_VARIABLE
        ]
    );
}

#[test]
fn here_doc_tokens_before_73() {
    let src = b"<?php
\t<<<\"CAT\"
\tCAT
CAT;";
    assert_eq!(
        ids(src, Version::new(7, 2)),
        [
            TokenId::T_START_HEREDOC,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_END_HEREDOC,
            ch(b';')
        ]
    );
}

#[test]
fn here_doc_unclosed() {
    let src = b"<?<<<'S'
";
    assert_eq!(ids(src, Version::new(7, 4)), [TokenId::T_START_HEREDOC]);
}

#[test]
fn inline_html_nop_tokens() {
    let src = b"<?php
\t\t$a; ?> test <?php
\t\t$a ?> test
\t";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            TokenId::T_VARIABLE,
            ch(b';'),
            TokenId::T_INLINE_HTML,
            TokenId::T_VARIABLE,
            ch(b';'),
            TokenId::T_INLINE_HTML
        ]
    );
}

#[test]
fn string_tokens_after_variable() {
    let src = b"<?php \"test \\\"$var\\\"\"";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'"')
        ]
    );
    assert_eq!(
        values(src, Version::new(7, 4)),
        ["\"", "test \\\"", "$var", "\\\"", "\""]
    );
}

#[test]
fn slash_after_variable() {
    let src = b"<?php $foo/3";
    assert_eq!(
        ids(src, Version::new(7, 4)),
        [TokenId::T_VARIABLE, ch(b'/'), TokenId::T_LNUMBER]
    );
    assert_eq!(values(src, Version::new(7, 4)), ["$foo", "/", "3"]);
}

#[test]
fn comment_end() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php //test", Version::new(7, 4));
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" "),
            tk(TokenId::T_COMMENT, b"//test")
        ]
    );
}

#[test]
fn comment_end_2() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php //", Version::new(7, 4));
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" "),
            tk(TokenId::T_COMMENT, b"//")
        ]
    );
}

#[test]
fn comment_end_3() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php #", Version::new(7, 4));
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" "),
            tk(TokenId::T_COMMENT, b"#")
        ]
    );
}

#[test]
fn attribute() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php #[ FooAttribute]", Version::new(7, 4));
    let tkn = lexer.lex();
    assert_eq!(
        free_floating(tkn),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" ")
        ]
    );
    assert_eq!(tkn.id, TokenId::T_ATTRIBUTE);
    assert_eq!(tkn.bytes(), b"#[");
}

#[test]
fn comment_new_line() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php //test
$a",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" "),
            tk(TokenId::T_COMMENT, b"//test\n")
        ]
    );
}

#[test]
fn comment_new_line_1() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php //test\r$a", Version::new(7, 4));
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" "),
            tk(TokenId::T_COMMENT, b"//test\r")
        ]
    );
}

#[test]
fn comment_new_line_2() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php #test\r
$a",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b" "),
            tk(TokenId::T_COMMENT, b"#test\r\n")
        ]
    );
}

#[test]
fn comment_with_php_end_tag() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\t//test?> test",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t"),
            tk(TokenId::T_COMMENT, b"//test")
        ]
    );
}

#[test]
fn inline_comment() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\t/*test*/",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t"),
            tk(TokenId::T_COMMENT, b"/*test*/")
        ]
    );
}

#[test]
fn inline_comment_2() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\t/*/*/",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t"),
            tk(TokenId::T_COMMENT, b"/*/*/")
        ]
    );
}

#[test]
fn empty_inline_comment() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\t/**/\x20",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t"),
            tk(TokenId::T_COMMENT, b"/**/"),
            tk(TokenId::T_WHITESPACE, b" ")
        ]
    );
}

#[test]
fn empty_inline_comment_2() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\t/***/",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t"),
            tk(TokenId::T_DOC_COMMENT, b"/***/")
        ]
    );
}

#[test]
fn method_call_tokens() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\t$a -> bar ( '' ) ;",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t")
        ]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
}

#[test]
fn yield_from_tokens() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php
\tyield from $a",
        Version::new(7, 4),
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [
            tk(TokenId::T_OPEN_TAG, b"<?php"),
            tk(TokenId::T_WHITESPACE, b"\n\t")
        ]
    );
    assert_eq!(
        free_floating(lexer.lex()),
        [tk(TokenId::T_WHITESPACE, b" ")]
    );
}

#[test]
fn var_name_byte_chars() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php $\x80 $\xff", Version::new(7, 4));
    assert_eq!(lexer.lex().bytes(), b"$\x80");
    assert_eq!(lexer.lex().bytes(), b"$\xff");
}

#[test]
fn string_var_name_byte_chars() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php \"$\x80 $\xff\"", Version::new(7, 4));
    assert_eq!(lexer.lex().bytes(), b"\"");
    assert_eq!(lexer.lex().bytes(), b"$\x80");
    assert_eq!(lexer.lex().bytes(), b" ");
    assert_eq!(lexer.lex().bytes(), b"$\xff");
    assert_eq!(lexer.lex().bytes(), b"\"");
}

#[test]
fn ignore_controll_characters() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php \x04 echo $b;", Version::new(7, 4));
    assert_eq!(lexer.lex().bytes(), b"echo");
    assert_eq!(lexer.lex().bytes(), b"$b");
    let expected = Error::new(
        "WARNING: Unexpected character in input: '\x04' (ASCII=4)",
        Some(Position::new(1, 1, 6, 7)),
    );
    assert_eq!(lexer.errors.last(), Some(&expected));
}

#[test]
fn ignore_controll_characters_at_string_var_offset() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php \"$a[test\x04]\";", Version::new(7, 4));
    assert_eq!(lexer.lex().bytes(), b"\"");
    assert_eq!(lexer.lex().bytes(), b"$a");
    assert_eq!(lexer.lex().bytes(), b"[");
    assert_eq!(lexer.lex().bytes(), b"test");
    assert_eq!(lexer.lex().bytes(), b"]");
}

#[test]
fn double_dollar() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php \"$$a\";", Version::new(7, 4));
    assert_eq!(lexer.lex().bytes(), b"\"");
    assert_eq!(lexer.lex().bytes(), b"$");
    assert_eq!(lexer.lex().bytes(), b"$a");
}

#[test]
fn triple_dollar() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php \"$$$a\";", Version::new(7, 4));
    assert_eq!(lexer.lex().bytes(), b"\"");
    assert_eq!(lexer.lex().bytes(), b"$$");
    assert_eq!(lexer.lex().bytes(), b"$a");
}

#[test]
fn unmatched_closing_brace_keeps_state() {
    assert_eq!(
        ids(b"<?php \"{$a}\"; } echo", Version::new(7, 4)).last(),
        Some(&TokenId::T_ECHO)
    );
}

#[test]
fn string_odd_backslash_run_escapes() {
    let src = b"<?php \"\\\\\\\"$a\\\\\\$b $c\"";
    assert_eq!(
        ids(src, Version::new(8, 4)),
        [
            ch(b'"'),
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            ch(b'"')
        ]
    );
    assert_eq!(
        values(src, Version::new(8, 4)),
        ["\"", "\\\\\\\"", "$a", "\\\\\\$b ", "$c", "\""]
    );
}

#[test]
fn string_var_property_ends_the_variable() {
    let src = b"<?php \"$a->b[0] $a->b->c\"";
    assert_eq!(
        ids(src, Version::new(8, 4)),
        [
            ch(b'"'),
            TokenId::T_VARIABLE,
            TokenId::T_OBJECT_OPERATOR,
            TokenId::T_STRING,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            TokenId::T_VARIABLE,
            TokenId::T_OBJECT_OPERATOR,
            TokenId::T_STRING,
            TokenId::T_ENCAPSED_AND_WHITESPACE,
            ch(b'"')
        ]
    );
    assert_eq!(
        values(src, Version::new(8, 4)),
        ["\"", "$a", "->", "b", "[0] ", "$a", "->", "b", "->c", "\""]
    );
}

#[test]
fn lone_carriage_return() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php\r$a\r= 1;\r", Version::new(8, 4));
    let mut actual = Vec::new();
    loop {
        let tkn = lexer.lex();
        let ff = ff_values(tkn).concat();
        if tkn.id.0 == 0 {
            actual.push((TokenId(0), String::new(), 0, ff));
            break;
        }
        let start_line = tkn.position.unwrap().start_line;
        actual.push((tkn.id, text(tkn.bytes()), start_line, ff));
    }
    let expected = [
        (TokenId::T_VARIABLE, "$a", 2, "<?php\r"),
        (ch(b'='), "=", 3, "\r"),
        (TokenId::T_LNUMBER, "1", 3, " "),
        (ch(b';'), ";", 3, ""),
        (TokenId(0), "", 0, "\r"),
    ];
    let expected: Vec<_> = expected
        .into_iter()
        .map(|(id, value, line, ff)| (id, value.to_string(), line, ff.to_string()))
        .collect();
    assert_eq!(actual, expected);
    assert!(lexer.errors.is_empty());
}

#[test]
fn halt_compiler_comments() {
    let arena = Arena::new();
    let (ids, last) = ids_and_eof(
        &arena,
        b"<?php __halt_compiler/* a */ /** b */( // c
) # d
;\x00/*data",
        Version::new(8, 0),
    );
    assert_eq!(
        ids,
        [TokenId::T_HALT_COMPILER, ch(b'('), ch(b')'), ch(b';')]
    );
    assert_eq!(ff_values(last).last().unwrap(), "\x00/*data");
}

#[test]
fn halt_compiler_multiline_comment() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php __halt_compiler/*

*/(
);",
        Version::new(8, 0),
    );
    lexer.lex();
    let tkn = lexer.lex();
    assert_eq!(tkn.id, ch(b'('));
    assert_eq!(tkn.position.unwrap().start_line, 3);
    let tkn = lexer.lex();
    assert_eq!(tkn.id, ch(b')'));
    assert_eq!(tkn.position.unwrap().start_line, 4);
}

#[test]
fn halt_compiler_attribute_is_not_comment() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(&arena, b"<?php __halt_compiler #[a]", Version::new(8, 0));
    lexer.lex();
    assert_eq!(lexer.lex().id, TokenId::T_ATTRIBUTE);
}

#[test]
fn halt_compiler_line_comment_stops_at_close_tag() {
    let arena = Arena::new();
    let mut lexer = Lexer::new(
        &arena,
        b"<?php __halt_compiler( // a ?>b",
        Version::new(8, 0),
    );
    lexer.lex();
    lexer.lex();
    let tkn = lexer.lex();
    assert_eq!(tkn.id, ch(b';'));
    assert_eq!(tkn.bytes(), b"?>");
    assert_eq!(ff_values(tkn).last().unwrap(), "// a ");
}

#[test]
fn readonly_scans_as_token() {
    let tokens = ids(b"<?php readonly ", Version::new(8, 2));
    assert_eq!(tokens.first(), Some(&TokenId::T_READONLY));
}

/// Concatenates every token with its free-floating tokens, as the printer would.
fn reprint(src: &[u8]) -> Vec<u8> {
    let arena = Arena::new();
    fn push(out: &mut Vec<u8>, tkn: &Token<'_>) {
        for child in tkn.free_floating.into_iter().flatten() {
            push(out, child);
        }
        out.extend_from_slice(tkn.bytes());
    }
    let mut lexer = Lexer::new(&arena, src, Version::new(8, 2));
    let mut out = Vec::new();
    loop {
        let tkn = lexer.lex();
        if tkn.id.0 == 0 {
            for child in tkn.free_floating.into_iter().flatten() {
                push(&mut out, child);
            }
            return out;
        }
        push(&mut out, tkn);
    }
}

#[test]
fn shebang_prints_back_unchanged() {
    let arena = Arena::new();
    let src = b"#!/usr/bin/env php
<?php

namespace App\\Bin;

use Symfony\\Component\\Console\\Application;

$application = new Application($kernel);

return $application;
";
    assert_eq!(text(&reprint(src)), text(src));
    let first = Lexer::new(&arena, src, Version::new(8, 2)).lex();
    let shebang = &first.free_floating.unwrap()[0];
    assert_eq!(shebang.id, TokenId::T_COMMENT);
    assert_eq!(shebang.bytes(), b"#!/usr/bin/env php\n");
}

#[test]
fn shebang_without_trailing_code_prints_back_unchanged() {
    let src = b"#!/usr/bin/env php\n<?php\necho 1;\n";
    assert_eq!(text(&reprint(src)), text(src));
}

#[test]
fn leading_inline_html_still_prints_back_unchanged() {
    let src = b"<h1>Title</h1>\n<?php\necho 1;\n";
    assert_eq!(text(&reprint(src)), text(src));
    assert_eq!(ids(src, Version::new(8, 2))[0], TokenId::T_INLINE_HTML);
}

#[test]
fn hash_comment_inside_code_prints_back_unchanged() {
    let arena = Arena::new();
    let src = b"<?php\n# a hash comment\necho 1;\n";
    assert_eq!(text(&reprint(src)), text(src));
    let echo = Lexer::new(&arena, src, Version::new(8, 2)).lex();
    assert_eq!(echo.id, TokenId::T_ECHO);
    assert_eq!(ff_values(echo), ["<?php", "\n", "# a hash comment\n"]);
}
