//! Port of the Go PHP 7 printer tests: parse, print, compare with the source.

mod common;

use common::*;
use php_parser::version::Version;

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_root() {
    let src = r#" <div>Hello</div> 
	<?php
	$a;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_identifier() {
    let src = r#"<? ;
	/* Foo */
	Foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_parameter_tmp() {
    let src = r#"<?php
	function foo ( foo & ... $foo = null ) {}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_parameter() {
    let src = r#"<?php
	function & foo (
		? int $a , & $b = null
		, \ Foo ...$c
	) : namespace  \ Bar \  baz \ quuz{
		;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_nullable() {
    let src = r#"<?php
	function & foo ( ? int $a ) {
		/* do nothing */
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_argument() {
    let src = r#"<?php
	foo ( $a , $b
		, ... $c ,
	) ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_names() {
    let src = r#"<?php
	foo ( ) ;
	\ foo ( ) ;
	namespace \ foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_magic_constant() {
    let src = r#"<?php
	__CLASS__     ;
	__DIR__       ;
	__FILE__      ;
	__FUNCTION__  ;
	__LINE__      ;
	__NAMESPACE__ ;
	__METHOD__    ;
	__TRAIT__     ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_number() {
    let src = r#"<?php
	// LNumber
	1234567890123456789 ;

	// DNumber
	12345678901234567890 ;
	0. ;
	.2 ;
	0.2 ;

	// binary LNumber
	0b0111111111111111111111111111111111111111111111111111111111111111 ;

	// binary DNumber
	0b1111111111111111111111111111111111111111111111111111111111111111 ;

	// HLNumber
	0x007111111111111111 ;

	// HDNumber
	0x8111111111111111 ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_string() {
    let src = r#"<?php
	'Hello' ;
	"Hello {$world } " ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_heredoc() {
    let src = r#"<?php
	foo(<<<EAP
test
EAP
, 'test'
);

<<<EAP
test
EAP;

<<<'EAP'
test
EAP;

<<<"EAP"
test
EAP;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_assign() {
    let src = r#"<?php
	$a = $b ;
	$a = & $b ;
	$a &= $b ;
	$a |= $b ;
	$a ^= $b ;
	$a ??= $b ;
	$a .= $b ;
	$a /= $b ;
	$a -= $b ;
	$a %= $b ;
	$a *= $b ;
	$a += $b ;
	$a **= $b ;
	$a <<= $b ;
	$a >>= $b ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_binary() {
    let src = r#"<?php
	$a & $b ;
	$a | $b ;
	$a ^ $b ;
	$a && $b ;
	$a || $b ;
	$a ?? $b ;
	$a . $b ;
	$a / $b ;
	$a == $b ;
	$a >= $b ;
	$a > $b ;
	$a === $b ;
	$a and $b ;
	$a or $b ;
	$a xor $b ;
	$a - $b ;
	$a % $b ;
	$a * $b ;
	$a != $b ;
	$a <> $b ;
	$a !== $b ;
	$a + $b ;
	$a ** $b ;
	$a << $b ;
	$a >> $b ;
	$a <= $b ;
	$a < $b ;
	$a <=> $b ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_cast() {
    let src = r#"<?php
	(  array     ) $a ;
	(  bool      ) $a ;
	(  boolean   ) $a ;
	(  real      ) $a ;
	(  double    ) $a ;
	(  float     ) $a ;
	(  int       ) $a ;
	(  integer   ) $a ;
	(  object    ) $a ;
	(  string    ) $a ;
	(  binary    ) $a ;
	(  unset     ) $a ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_array_dim_fetch() {
    let src = r#"<?php
	FOO [ ] ;
	FOO [ 1 ] ;
	$a [ ] ;
	$a [ 1 ] ;
	$a { 1 } ;
	new $a [ ] ;
	new $a [ 1 ] ;
	new $a { 1 } ;
	"$a[1]test" ;
	"${ a [ 1 ] }test" ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_array_item() {
    let src = r#"<?php
	$foo = [
		$world ,
		& $world ,
		'Hello' => $world ,
		... $unpack
	] ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_array() {
    let src = r#"<?php
	array ( /* empty array */ ) ;
	array ( 0 , 2 => 2 ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_bitwise_not() {
    let src = r#"<?php
	~ $var ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_boolean_not() {
    let src = r#"<?php
	! $var ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_class_const_fetch() {
    let src = r#"<?php
	$var :: CONST ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_clone() {
    let src = r#"<?php
	clone $var ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_closure_use() {
    let src = r#"<?php
	$a = function ( ) use ( $a , & $b ) {
		// do nothing
	} ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_closure() {
    let src = r#"<?php
	$a  = static function & ( ) : void {
		// do nothing
	} ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_arrow_function() {
    let src = r#"<?php
	$a = static fn & ( $b ) : void => $c ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_const_fetch() {
    let src = r#"<?php
	null ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_empty() {
    let src = r#"<?php
	empty ( $a ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_error_suppress() {
    let src = r#"<?php
	@ foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_eval() {
    let src = r#"<?php
	eval ( " " ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_exit() {
    let src = r#"<?php
	exit ;
	exit ( ) ;
	exit (1) ;
	exit ( 1 );
	die ;
	die ( ) ;
	die (1) ;
	die ( 1 );
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_function_call() {
    let src = r#"<?php
	foo ( ) ;
	$var ( $a , ... $b , $c ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_include() {
    let src = r#"<?php
	include 'foo' ;
	include_once 'bar' ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_instance_of() {
    let src = r#"<?php
	$a instanceof Foo ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_isset() {
    let src = r#"<?php
	isset ( $a , $b [ 2 ] , ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_list() {
    let src = r#"<?php
	list( , $var , ) = $b ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_method_call() {
    let src = r#"<?php
	$a -> bar ( $arg , ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_new() {
    let src = r#"<?php

	new Foo ;

	new Foo ( $a, $b ) ;

	new class ( $c ) extends Foo implements Bar , Baz {

	} ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_inc_dec() {
    let src = r#"<?php
	++ $a ;
	-- $a ;
	$a ++ ;
	$a -- ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_print() {
    let src = r#"<?php
	print $a ;
	print ( $a ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_property_fetch() {
    let src = r#"<?php
	$a -> b ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_reference() {
    let src = r#"<?php
	$a = & $b ;
	$a = [ & $b ] ;
	$a = [ $b => & $c ] ;

	$a = function ( ) use ( & $b ) {
		// do nothing
	} ;

	foreach ( $a as & $b ) {
		// do nothing
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_require() {
    let src = r#"<?php
	require __DIR__ . '/folder' ;
	require_once $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_shell_exec() {
    let src = "<?php ` {$v} cmd ` ; ";
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_short_array() {
    let src = r#"<?php
	$a = [ ] ;
	$a = [ 0 ] ;
	$a = [
		1 => & $b , // one
		$c       , /* two */ 
	] ;
	$a = [0, 1, 2] ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_short_list() {
    let src = r#"<?php
	[ 
		/* skip */,
		$b 
		/* skip */,
	] = $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_static_call() {
    let src = r#"<?php
	Foo :: bar ( $a , $b ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_static_property_fetch() {
    let src = r#"<?php
	Foo :: $bar ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_ternary() {
    let src = r#"<?php
	$a ? $b : $c ;
	$a ? : $c ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_unary() {
    let src = r#"<?php
	- $a ;
	+ $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_variable() {
    let src = r#"<?php
	$ /* variable variable comment */ $var ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_yield() {
    let src = r#"<?php
	yield $a ;
	yield $k => $v ;
	yield from $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_alt_if() {
    let src = r#"<?php
	if ( 1 ) :
		// do nothing
	elseif ( 2 ) :
	elseif ( 3 ) :
		;
	else :
		;
	endif ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_alt_for() {
    let src = r#"<?php
	for ( $a ; $b ; $c ) :
	endfor ;
	
	for ( ; ; ) :
	endfor ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_alt_foreach() {
    let src = r#"<?php
	foreach ( $a as $k => & $v ) :
		echo $v ;
	endforeach ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_alt_switch() {
    let src = r#"<?php

	switch ( $a ) : 
	case 1 : 
		;
	case 2 : ;
	case 3 :
		 ;
	default :
		;
	endswitch ;
	

	switch ( $a ) : ;
	case 1 ; ;
	default ; ;
	endswitch ;

	switch ( $a ) :
	endswitch ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_alt_while() {
    let src = r#"<?php

	while ( $a ) :
		// do nothing
	endwhile ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_break() {
    let src = r#"<?php

	break ;
	break 1 ;
	break ( 2 ) ;
"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_class_method() {
    let src = r#"<?php
	class Foo {
		/**
		 * abstract method
		 */
		public static function & greet ( ? Foo $a ) : void ;
		
		function greet ( string $a )
		{
			return 'hello' ;
		}
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_class() {
    let src = r#"<?php
	abstract final class Foo extends Bar implements Baz , Quuz {
		
	}

	new class ( $c, $a ) extends Foo implements Bar , Baz {

	} ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_class_const_list() {
    let src = r#"<?php
	class Foo {
		public const FOO = 'f' , BAR = 'b' ;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_const_list() {
    let src = r#"<?php
	const FOO = 1 , BAR = 2 ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_continue() {
    let src = r#"<?php

	continue ;
	continue 1 ;
	continue ( 2 ) ;
"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_declare() {
    let src = r#"<?php
	declare ( FOO = 'bar' , BAR = "foo" ) ;
	declare ( FOO = 'bar' ) $a ;
	declare ( FOO = 'bar' ) { }

	declare ( FOO = 'bar' ) : enddeclare ;
	declare ( FOO = 'bar' ) :
		;
	enddeclare ;
"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_do_while() {
    let src = r#"<?php
	do {
		;
	} while ( $a ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_echo() {
    let src = r#"<?php
	echo '' ;
	echo $a , ' ' , PHP_EOL;

	?>

	<?= $a, $b ?>
	<?= $c ; 

"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_if_expression() {
    let src = r#"<?php
	$a ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_for() {
    let src = r#"<?php
	for ( $i = 0 ; $i < 3 ; $i ++ ) 
		echo $i . PHP_EOL;
	
	for ( ; ; ) {

	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_foreach() {
    let src = r#"<?php
	foreach ( $a as $k => & $v ) {
		;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_function() {
    let src = r#"<?php
	function & foo ( ) : void {
		;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_global() {
    let src = r#"<?php
	global $a , $b ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_goto() {
    let src = r#"<?php
	goto Foo ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_group_use() {
    let src = r#"<?php
	use function Foo \ { Bar as Baz , Quuz , } ;
	use Foo \ { function Bar as Baz , const Quuz } ;
	use \ Foo \ { function Bar as Baz , const Quuz , } ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_halt_compiler() {
    let src = r#"<?php
	__halt_compiler ( ) ;
	this text is ignored by parser
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_if_else_if_else() {
    let src = r#"<?php
	if ( 1 ) ;
	elseif ( 2 ) {
		;
	}
	else if ( 3 ) $a;
	else { }"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_inline_html() {
    let src = r#"<?php
	$a;?>test<? "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_shebang() {
    let src = r#"#!/usr/bin/env php
	<?php
	$a;?>test<? "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_interface() {
    let src = r#"<?php
	interface Foo extends Bar , Baz {

	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_goto_label() {
    let src = r#"<?php
	Foo : $b ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_namespace() {
    let src = r#"<?php
	namespace Foo \ Bar ; 
	namespace Baz {

	}
	namespace {
		
	}
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_nop() {
    let src = "<?php ";
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_property_list() {
    let src = r#"<?php
	class Foo {
		var $a = '' , $b = null ;
		private $c ;
		public static Bar $d ;
		
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_return() {
    let src = r#"<?php
	class Foo {
		function bar ( )
		{
			return null ;
		}
	}

	function foo ( )
	{
		return $a ;
	}

	function bar ( )
	{
		return ;
	}
"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_static_var() {
    let src = r#"<?php
	static $a , $b = foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_stmt_list() {
    let src = r#"<?php
	{
		;
	}
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_switch() {
    let src = r#"<?php

	switch ( $a ) {
		case 1 : ;
		default : ;
	}
	switch ( $a ) { ;
		case 1 ; ;
		default ; ;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_throw() {
    let src = r#"<?php
	throw new \ Exception ( "msg" ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_trait_use() {
    let src = r#"<?php
	class foo {
		use \ foo , bar ;
		use foo , \ bar { }
		use \ foo , \ bar {
			foo :: a as b ;
			bar :: a insteadof foo ;
			foo :: c as public ;
			foo :: d as public e;
			f as g ;
		}
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_trait() {
    let src = r#"<?php
	trait foo {
		function bar ( ) { }
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_try_catch_finally() {
    let src = r#"<?php

	try {

	} catch ( \ Exception | \ Foo \ Bar $e) {

	} finally {

	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_unset() {
    let src = r#"<?php
	unset ( $a ) ;
	unset ( $a , $b , ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_use_list() {
    let src = r#"<?php
	use Foo ;
	use \ Foo as Bar ;
	use function \ Foo as Bar ;
	use const Foo as Bar, baz ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_while() {
    let src = r#"<?php
	while ( $a ) echo '' ;
	while ( $a ) { }
	while ( $a ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_parentheses() {
    let src = r#"<?php
	$b = (($a));
	$b = ( ($a) );
	$b = ( ( $a ) );
	$b = ( ($a ));
	$b = (( $a) );

	( $a + $b ) * 2 ;
	( $ $foo . 'foo' ) :: { $bar . 'bar' } ( ) ;
	( $ $foo ) [ 'bar' ] ;
	$ { $a . 'b' } -> call ( ) ;
	$a -> { $b . 'b' } ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_complex_string1() {
    let src = r#"<?php
	// "test $foo" ;
	"test $foo[1]" ;
	"test $foo[-1]" ;
	"test $foo[112345678901234567890] " ;
	"test $foo[-112345678901234567890] " ;
	"test $foo[a]" ;
	"test $foo[$bar]" ;
	"test $foo->bar" ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_complex_string2() {
    let src = r#"<?php
	"test ${ foo }" ;
	"test ${ foo . 'bar' }" ;
	"test ${ foo [ ] }" ;
	"test ${ foo [ $b ] }" ;
	"test ${ foo [ 1 ] }" ;
	"test ${ foo [ 'expr' . $bar ] }" ;
	"test ${ $foo }" ;
	"test ${ $foo -> bar }" ;
	"test ${ $foo -> bar ( ) }" ;
	"test ${ $a . '' }" ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_complex_string3() {
    let src = r#"<?php
	"test ${foo}" ;
	"test ${foo[0]}";
	"test ${foo::$bar}";
	"test ${foo }" ;
	"test ${foo . 'bar' }" ;
	"test ${foo [ ] }" ;
	"test ${foo [ $b ] }" ;
	"test ${foo [ 1 ] }" ;
	"test ${foo [ 'expr' . $bar ] }" ;
	"test ${$foo }" ;
	"test ${$foo -> bar }" ;
	"test ${$foo -> bar ( ) }" ;
	"test ${$a . '' }" ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
#[ignore = "needs parser"]
fn test_parse_and_print_complex_string4() {
    let src = r#"<?php
	"test {$foo }" ;
	"test {$foo [ ] }" ;
	"test {$foo [ 1 ] }" ;
	"test {$foo -> bar }" ;
	"test {$foo -> bar ( ) }" ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

/// Port of Go's `Example_php7`: parse, rename the namespace, print.
fn example(version: Version) {
    let src = "<?php

namespace Foo;

abstract class Bar extends Baz
{
    public function greet()
    {
        echo \"Hello\";
        // some comment
    }
}
\t";

    let config = php_parser::Config {
        version: Some(version),
    };
    let mut root = php_parser::parse(src.as_bytes(), config)
        .unwrap()
        .root
        .expect("root node");

    // change namespace
    let php_parser::ast::Node::Root(root_node) = &mut root else {
        panic!("not a root node");
    };
    let Some(php_parser::ast::Node::StmtNamespace(namespace)) =
        root_node.stmts.as_mut().and_then(|stmts| stmts.first_mut())
    else {
        panic!("not a namespace");
    };
    let Some(php_parser::ast::Node::Name(name)) = namespace.name.as_mut() else {
        panic!("not a name");
    };
    name.parts
        .get_or_insert_with(Vec::new)
        .push(php_parser::ast::Node::from(php_parser::ast::NamePart {
            value: b("Quuz"),
            ..Default::default()
        }));

    let expected = "<?php

namespace Foo\\Quuz;

abstract class Bar extends Baz
{
    public function greet()
    {
        echo \"Hello\";
        // some comment
    }
}";
    let actual = print(&root, php_parser::visitor::printer::PrinterState::Html);
    assert_eq!(actual.trim(), expected);
}

#[test]
#[ignore = "needs parser"]
fn example_php7() {
    example(Version::new(7, 4));
}
