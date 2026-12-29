//! Port of the Go PHP 8 printer tests: parse, print, compare with the source.

#[macro_use]
mod common;

use common::*;
use php_parser::version::Version;

#[test]
fn test_parse_and_print_php8_root() {
    let src = r#" <div>Hello</div> 
	<?php
	$a;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_identifier() {
    let src = r#"<? ;
	/* Foo */
	Foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_parameter_tmp() {
    let src = r#"<?php
	function foo ( foo & ... $foo = null ) {}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_parameter() {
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
fn test_parse_and_print_php8_nullable() {
    let src = r#"<?php
	function & foo ( ? int $a ) {
		/* do nothing */
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_argument() {
    let src = r#"<?php
	foo ( $a , $b
		, ... $c ,
	) ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_attributes() {
    let src = r#"<?php
	#[ FooAttribute , BarAttribute ( $arg ) , ]
	function foo ( ) { } "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_names() {
    let src = r#"<?php
	foo ( ) ;
	\ foo ( ) ;
	namespace \ foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_magic_constant() {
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
fn test_parse_and_print_php8_number() {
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
fn test_parse_and_print_php8_string() {
    let src = r#"<?php
	'Hello' ;
	"Hello {$world } " ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_heredoc() {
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
fn test_parse_and_print_php8_empty_heredoc() {
    let src = "<?php\n$a = <<<E\nE;\n$b = <<<\"EOT\"\n  EOT;\n$c = <<<'EOT'\n\t\tEOT;\n";
    assert_eq!(parse_and_print(src, Version::new(8, 4)), src);
}

#[test]
fn test_parse_and_print_php8_inline_heredoc() {
    let src = "<?php\nfoo(<<<EOT\n  x\n  EOT, 1);\nfoo(<<<EOT\n  x\n  EOT)->bar();\n";
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_assign() {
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
fn test_parse_and_print_php8_binary() {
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
fn test_parse_and_print_php8_cast() {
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
fn test_parse_and_print_php8_array_dim_fetch() {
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
fn test_parse_and_print_php8_array_item() {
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
fn test_parse_and_print_php8_array() {
    let src = r#"<?php
	array ( /* empty array */ ) ;
	array ( 0 , 2 => 2 ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_bitwise_not() {
    let src = r#"<?php
	~ $var ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_boolean_not() {
    let src = r#"<?php
	! $var ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_class_const_fetch() {
    let src = r#"<?php
	$var :: CONST ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_clone() {
    let src = r#"<?php
	clone $var ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_closure_use() {
    let src = r#"<?php
	$a = function ( ) use ( $a , & $b ) {
		// do nothing
	} ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_closure() {
    let src = r#"<?php
	$a  = static function & ( ) : void {
		// do nothing
	} ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_arrow_function() {
    let src = r#"<?php
	$a = static fn & ( $b ) : void => $c ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_attributed_closure() {
    let src = r#"<?php
	$a  = /* c */ #[ Foo ] #[ Bar ( 1 ) ] static function & ( ) : void {
		// do nothing
	} ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_attributed_arrow_function() {
    let src = r#"<?php
	$a = #[ Foo ]
	static fn & ( $b ) : void => $c ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_const_fetch() {
    let src = r#"<?php
	null ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_empty() {
    let src = r#"<?php
	empty ( $a ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_error_suppress() {
    let src = r#"<?php
	@ foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_eval() {
    let src = r#"<?php
	eval ( " " ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_exit() {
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
fn test_parse_and_print_php8_function_call() {
    let src = r#"<?php
	foo ( ) ;
	$var ( $a , ... $b , $c ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_include() {
    let src = r#"<?php
	include 'foo' ;
	include_once 'bar' ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_instance_of() {
    let src = r#"<?php
	$a instanceof Foo ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_isset() {
    let src = r#"<?php
	isset ( $a , $b [ 2 ] , ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_list() {
    let src = r#"<?php
	list( , $var , ) = $b ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_method_call() {
    let src = r#"<?php
	$a -> bar ( $arg , ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_new() {
    let src = r#"<?php

	new Foo ;

	new Foo ( $a, $b ) ;

	new class ( $c ) extends Foo implements Bar , Baz {

	} ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_new_readonly_anonymous() {
    let src = r#"<?php

	new readonly class ( $c ) extends Foo implements Bar , Baz {

	} ; "#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_inc_dec() {
    let src = r#"<?php
	++ $a ;
	-- $a ;
	$a ++ ;
	$a -- ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_print() {
    let src = r#"<?php
	print $a ;
	print ( $a ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_property_fetch() {
    let src = r#"<?php
	$a -> b ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_reference() {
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
fn test_parse_and_print_php8_require() {
    let src = r#"<?php
	require __DIR__ . '/folder' ;
	require_once $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_shell_exec() {
    let src = "<?php ` {$v} cmd ` ; ";
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_short_array() {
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
fn test_parse_and_print_php8_short_list() {
    let src = r#"<?php
	[ 
		/* skip */,
		$b 
		/* skip */,
	] = $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_static_call() {
    let src = r#"<?php
	Foo :: bar ( $a , $b ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_static_property_fetch() {
    let src = r#"<?php
	Foo :: $bar ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_ternary() {
    let src = r#"<?php
	$a ? $b : $c ;
	$a ? : $c ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_unary() {
    let src = r#"<?php
	- $a ;
	+ $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_variable() {
    let src = r#"<?php
	$ /* variable variable comment */ $var ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_yield() {
    let src = r#"<?php
	yield $a ;
	yield $k => $v ;
	yield from $a ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_alt_if() {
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
fn test_parse_and_print_php8_alt_for() {
    let src = r#"<?php
	for ( $a ; $b ; $c ) :
	endfor ;
	
	for ( ; ; ) :
	endfor ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_alt_foreach() {
    let src = r#"<?php
	foreach ( $a as $k => & $v ) :
		echo $v ;
	endforeach ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_alt_switch() {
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
fn test_parse_and_print_php8_alt_while() {
    let src = r#"<?php

	while ( $a ) :
		// do nothing
	endwhile ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_break() {
    let src = r#"<?php

	break ;
	break 1 ;
	break ( 2 ) ;
"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_class_method() {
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
fn test_parse_and_print_php8_class() {
    let src = r#"<?php
	abstract final class Foo extends Bar implements Baz , Quuz {
		
	}

	new class ( $c, $a ) extends Foo implements Bar , Baz {

	} ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_class_const_list() {
    let src = r#"<?php
	class Foo {
		public const FOO = 'f' , BAR = 'b' ;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_const_list() {
    let src = r#"<?php
	const FOO = 1 , BAR = 2 ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_continue() {
    let src = r#"<?php

	continue ;
	continue 1 ;
	continue ( 2 ) ;
"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_declare() {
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
fn test_parse_and_print_php8_do_while() {
    let src = r#"<?php
	do {
		;
	} while ( $a ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_echo() {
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
fn test_parse_and_print_php8_if_expression() {
    let src = r#"<?php
	$a ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_for() {
    let src = r#"<?php
	for ( $i = 0 ; $i < 3 ; $i ++ ) 
		echo $i . PHP_EOL;
	
	for ( ; ; ) {

	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_foreach() {
    let src = r#"<?php
	foreach ( $a as $k => & $v ) {
		;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_function() {
    let src = r#"<?php
	function & foo ( ) : void {
		;
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_global() {
    let src = r#"<?php
	global $a , $b ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_goto() {
    let src = r#"<?php
	goto Foo ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_group_use() {
    let src = r#"<?php
	use function Foo \ { Bar as Baz , Quuz , } ;
	use Foo \ { function Bar as Baz , const Quuz } ;
	use \ Foo \ { function Bar as Baz , const Quuz , } ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_halt_compiler() {
    let src = r#"<?php
	__halt_compiler ( ) ;
	this text is ignored by parser
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_if_else_if_else() {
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
fn test_parse_and_print_php8_inline_html() {
    let src = r#"<?php
	$a;?>test<? "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_shebang() {
    let src = r#"#!/usr/bin/env php
	<?php
	$a;?>test<? "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_interface() {
    let src = r#"<?php
	interface Foo extends Bar , Baz {

	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_goto_label() {
    let src = r#"<?php
	Foo : $b ; "#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_namespace() {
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
fn test_parse_and_print_php8_nop() {
    let src = "<?php ";
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_property_list() {
    let src = r#"<?php
	class Foo {
		var $a = '' , $b = null ;
		private $c ;
		public static Bar $d ;
		
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_return() {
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
fn test_parse_and_print_php8_static_var() {
    let src = r#"<?php
	static $a , $b = foo ( ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_stmt_list() {
    let src = r#"<?php
	{
		;
	}
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_switch() {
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
fn test_parse_and_print_php8_throw() {
    let src = r#"<?php
	throw new \ Exception ( "msg" ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_trait_use() {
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
fn test_parse_and_print_php8_trait() {
    let src = r#"<?php
	trait foo {
		function bar ( ) { }
	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_try_catch_finally() {
    let src = r#"<?php

	try {

	} catch ( \ Exception | \ Foo \ Bar $e) {

	} finally {

	}"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_unset() {
    let src = r#"<?php
	unset ( $a ) ;
	unset ( $a , $b , ) ;"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_use_list() {
    let src = r#"<?php
	use Foo ;
	use \ Foo as Bar ;
	use function \ Foo as Bar ;
	use const Foo as Bar, baz ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_while() {
    let src = r#"<?php
	while ( $a ) echo '' ;
	while ( $a ) { }
	while ( $a ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_parentheses() {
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
fn test_parse_and_print_php8_complex_string1() {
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
fn test_parse_and_print_php8_complex_string2() {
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
fn test_parse_and_print_php8_complex_string3() {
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
fn test_parse_and_print_php8_complex_string4() {
    let src = r#"<?php
	"test {$foo }" ;
	"test {$foo [ ] }" ;
	"test {$foo [ 1 ] }" ;
	"test {$foo -> bar }" ;
	"test {$foo -> bar ( ) }" ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(7, 4)), src);
}

#[test]
fn test_parse_and_print_php8_match() {
    let src = r#"<?php
	$a = match ( $x ) {
		1 , 2 => 'low' ,
		3 => 'mid' ,
		default => 'high' ,
	} ;
	match ( true ) { } ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_constructor_promotion() {
    let src = r#"<?php
	class Point {
		public function __construct (
			public int $x = 0 ,
			protected string $name = 'p' ,
			private float ...$rest
		) { }
	}"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_named_arguments() {
    let src = r#"<?php
	foo ( name : $a , value : 1 ) ;
	new Point ( x : 1 , y : 2 ) ;
	"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_property_hooks() {
    let src = r#"<?php
	abstract class A {
		// before
		public string $name = 'a' /* after default */ {
			#[ Pure ] final get => $this -> name ;
			set ( string $value , ) { $this -> name = $value ; }
		}
		abstract public array $items { & get ; set ; }
		public $empty { }
		public private(set) int $count ;
		public function __construct (
			public int $i { get => 1 ; } ,
			protected(set) int $j = 2 { set => $value ; } ,
		) { }
	}
	interface HasName { public string $name { get ; } }"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

/// Port of Go's `Example_php8` (which, like the Go helper `parsePHP8`, uses the PHP 7.4 grammar).
#[test]
fn example_php8() {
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
        version: Some(Version::new(7, 4)),
    };
    let mut root = php_parser::parse(arena(), src.as_bytes(), config)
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
        .get_or_insert_with(|| list![])
        .push(n!(NamePart { value: b("Quuz") }));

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
fn test_parse_and_print_php8_dereferenceable_scalars() {
    let src = r#"<?php
	"$str"[0];
	"foo"[1];
	__DIR__[0];
	__FILE__[0][1];
	"#;
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php8_match_arm_trailing_comma() {
    let src = r#"<?php
	match ( $icon ) {
		'thumb-left' ,
		'thumb-right' ,
		=> 1 ,
		default => 2 ,
	} ;
	"#;
    let result = php_parser::parse(
        arena(),
        src.as_bytes(),
        php_parser::Config {
            version: Some(Version::new(8, 0)),
        },
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php85_clone_with() {
    let src = r#"<?php
	return clone ( $this , $properties ) ;
	clone ( $this , [ 'name' => $name ] ) ;
	CLONE ( $a , withProperties : [ ] , ) ;
	clone ( object : $a ) ;
	clone ( ... $arguments ) ;
	clone ( $a , ) ;
	clone ( ... ) ;
	clone ( ) ;
	clone ( $a ) -> b ;
	clone $a ;
	"#;
    let result = php_parser::parse(
        arena(),
        src.as_bytes(),
        php_parser::Config {
            version: Some(Version::new(8, 5)),
        },
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(parse_and_print(src, Version::new(8, 5)), src);
}

#[test]
fn test_parse_and_print_php8_nullsafe_property_fetch_in_string() {
    let src = r#"<?php
	"$user?->name?->first $user->name" ;
	`ls $user?->dir` ;
	<<<TEXT
	a $user?->name
	TEXT ;
	"$user?-> $user? $user?->1" ;
	"#;
    let result = php_parser::parse(
        arena(),
        src.as_bytes(),
        php_parser::Config {
            version: Some(Version::new(8, 0)),
        },
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let root = result.root.as_ref().unwrap();
    let dump = php_parser::visitor::dumper::Dumper::new().dump(root);
    assert_eq!(dump.matches("ExprNullsafePropertyFetch").count(), 3);
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

#[test]
fn test_parse_and_print_php84_exit_arguments() {
    let src = r#"<?php
	exit ( status : 1 ) ;
	die ( status : 'failure' ) ;
	\exit ( status : foo ( ) ) ;
	exit ( ... $a ) ;
	exit ( 1 , ) ;
	exit ( 1 ) ;
	exit ( ) ;
	exit ;
	"#;
    let result = php_parser::parse(
        arena(),
        src.as_bytes(),
        php_parser::Config {
            version: Some(Version::new(8, 4)),
        },
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let root = result.root.as_ref().unwrap();
    let dump = php_parser::visitor::dumper::Dumper::new().dump(root);
    assert_eq!(dump.matches("ExprFunctionCall").count(), 6);
    assert_eq!(dump.matches("ExprExit").count(), 3);
    assert_eq!(parse_and_print(src, Version::new(8, 4)), src);
}

#[test]
fn test_parse_and_print_php8_real_cast() {
    let src = r#"<?php
	(  real  ) $a ;
	( REAL ) $a ;
	"#;
    let result = php_parser::parse(
        arena(),
        src.as_bytes(),
        php_parser::Config {
            version: Some(Version::new(8, 0)),
        },
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let root = result.root.as_ref().unwrap();
    let dump = php_parser::visitor::dumper::Dumper::new().dump(root);
    assert_eq!(dump.matches("ExprCastDouble").count(), 2);
    assert_eq!(parse_and_print(src, Version::new(8, 0)), src);
}

/// PHP 8.4 dereferences a new anonymous class without parentheses around it.
#[test]
fn test_parse_and_print_php8_new_anonymous_class_dereferenced() {
    for suffix in [
        "->run()", "?->run()", "->name", "::NAME", "::$name", "::run()", "[0]", "()",
    ] {
        for class in [
            "class {}",
            "class (1) extends Foo {}",
            "#[Bar] class {}",
            "readonly class {}",
        ] {
            let src = format!("<?php $a = new {class} {suffix} ;");
            assert_eq!(parse_and_print(&src, Version::new(8, 4)), src);
        }
    }
}
