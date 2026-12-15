# c1 — zustand

Commit: `e76346b36c1e29e4de747996748fda3b22cda6d9` · Tool: tocapu · Date: 2026-12-15T04:56:09Z · OS: windows · Language: typescript · Source: https://github.com/pmndrs/zustand

Files: 12; symbols seen: 1605; passed: 609; failed: 0; refused: 996

By kind (passed, failed, refused): {"Class": (2, 0, 0), "Constant": (469, 0, 126), "Function": (54, 0, 426), "Interface": (8, 0, 0), "Method": (6, 0, 12), "Variable": (60, 0, 5), "field": (9, 0, 427), "module": (1, 0, 0)}

## Failures


## First 50 refusals

- tests/basic.test.tsx | /afterEach() callback | Function | missing body
- tests/basic.test.tsx | /it('creates a store hook and api object') callback | Function | missing body
- tests/basic.test.tsx | /it('creates a store hook and api object') callback/params | Variable | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('creates a store hook and api object') callback/result | Constant | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('creates a store hook and api object') callback/result/create() callback | Function | missing body
- tests/basic.test.tsx | /it('creates a store hook and api object') callback/params | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('creates a store hook and api object') callback/result | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('uses the store with no args') callback | Function | missing body
- tests/basic.test.tsx | /it('uses the store with no args') callback/useBoundStore/create() callback | Function | missing body
- tests/basic.test.tsx | /it('uses the store with no args') callback/Counter/count | Constant | missing body
- tests/basic.test.tsx | /it('uses the store with no args') callback/Counter/inc | Constant | missing body
- tests/basic.test.tsx | /it('uses the store with selectors') callback | Function | missing body
- tests/basic.test.tsx | /it('uses the store with selectors') callback/useBoundStore/create() callback | Function | missing body
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback | Function | missing body
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback/useBoundStore/createWithEqualityFn() callback | Function | missing body
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback/setState | Constant | missing body
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback/act() callback | Function | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback/act() callback/item | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback/act() callback | Function | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('uses the store with a selector and equality checker') callback/act() callback/item | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('only re-renders if selected state has changed') callback | Function | missing body
- tests/basic.test.tsx | /it('only re-renders if selected state has changed') callback/useBoundStore/create() callback | Function | missing body
- tests/basic.test.tsx | /it('can batch updates') callback | Function | missing body
- tests/basic.test.tsx | /it('can batch updates') callback/useBoundStore/create() callback | Function | missing body
- tests/basic.test.tsx | /it('can batch updates') callback/Counter/count | Constant | missing body
- tests/basic.test.tsx | /it('can batch updates') callback/Counter/inc | Constant | missing body
- tests/basic.test.tsx | /it('can batch updates') callback/Counter/useEffect() callback | Function | missing body
- tests/basic.test.tsx | /it('can update the selector') callback | Function | missing body
- tests/basic.test.tsx | /it('can update the selector') callback/useBoundStore/create() callback | Function | missing body
- tests/basic.test.tsx | /it('can update the selector') callback/rerender | Constant | missing body
- tests/basic.test.tsx | /it('can update the equality checker') callback | Function | missing body
- tests/basic.test.tsx | /it('can update the equality checker') callback/useBoundStore/createWithEqualityFn() callback | Function | missing body
- tests/basic.test.tsx | /it('can update the equality checker') callback/setState | Constant | missing body
- tests/basic.test.tsx | /it('can update the equality checker') callback/Component/value | Constant | missing body
- tests/basic.test.tsx | /it('can update the equality checker') callback/rerender | Constant | missing body
- tests/basic.test.tsx | /it('can update the equality checker') callback/act() callback | Function | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can update the equality checker') callback/act() callback/value | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can update the equality checker') callback/act() callback | Function | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can update the equality checker') callback/act() callback/value | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback | Function | missing body
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/useBoundStore/createWithEqualityFn() callback | Function | missing body
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/setState | Constant | missing body
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/rerender | Constant | missing body
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/act() callback | Function | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/act() callback/value | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/act() callback | Function | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can call useBoundStore with progressively more arguments') callback/act() callback/value | field | ambiguous/not found: 2 matches
- tests/basic.test.tsx | /it('can throw an error in selector') callback | Function | missing body
- tests/basic.test.tsx | /it('can throw an error in selector') callback/initialState/value | field | missing body
- tests/basic.test.tsx | /it('can throw an error in selector') callback/useBoundStore/create() callback | Function | missing body

Wall: 44.866 s; median replace: 0.028 s; git diff: clean
Left behind: []
