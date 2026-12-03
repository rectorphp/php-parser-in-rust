use php_parser::ast::*;
use php_parser::position::Position;
use php_parser::token::{Token, TokenId};
use php_parser::visitor::dumper::Dumper;

#[test]
fn dumper_root() {
    let arena = Arena::new();
    let node: Node<'_> = Root {
        position: Some(Position::new(1, 2, 3, 4)),
        stmts: Some(Vec::from_iter_in([StmtNop::default().node(&arena)], &arena)),
        end_tkn: Some(arena.alloc(Token {
            free_floating: Some(arena.alloc_slice_copy(&[Token {
                id: TokenId::T_WHITESPACE,
                value: Some(b" "),
                position: Some(Position::new(1, 2, 3, 4)),
                ..Default::default()
            }])),
            ..Default::default()
        })),
        ..Default::default()
    }
    .node(&arena);

    let actual = Dumper::new().with_tokens().with_positions().dump(&node);

    let expected = r#"&ast.Root{
	Position: &position.Position{
		StartLine: 1,
		EndLine:   2,
		StartPos:  3,
		EndPos:    4,
	},
	Stmts: []ast.Vertex{
		&ast.StmtNop{
		},
	},
	EndTkn: &token.Token{
		FreeFloating: []*token.Token{
			{
				ID: token.T_WHITESPACE,
				Value: []byte(" "),
				Position: &position.Position{
					StartLine: 1,
					EndLine:   2,
					StartPos:  3,
					EndPos:    4,
				},
			},
		},
	},
},
"#;
    assert_eq!(expected, actual);
}
