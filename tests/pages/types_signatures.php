<?php
namespace S1 { class A { function m(int $x) {} } class B extends A { function m(int|string $x) {} } echo "widen_param\n"; }
namespace S2 { class A { function m(int $x) {} } class B extends A { function m($x) {} } echo "untype_param\n"; }
namespace S3 { class A { function m($x) {} } class B extends A { function m(mixed $x) {} } echo "mixed_param\n"; }
namespace S4 { class A { function m(): int|string { return 1; } } class B extends A { function m(): int { return 1; } } echo "narrow_ret\n"; }
namespace S5 { class A { function m() { return 1; } } class B extends A { function m(): int { return 1; } } echo "add_ret\n"; }
namespace S6 { class A { function m(): int { return 1; } } class B extends A { function m(): never { throw new Exception; } } echo "never_ret\n"; }
namespace S7 { class P {} class Q extends P {} class A { function m(Q $x) {} } class B extends A { function m(P $x) {} } echo "class_param_widen\n"; }
namespace S8 { class P {} class Q extends P {} class A { function m(): P { return new P; } } class B extends A { function m(): Q { return new Q; } } echo "class_ret_narrow\n"; }
namespace S9 { class P {} class A { function m(): object { return new P; } } class B extends A { function m(): P { return new P; } } echo "obj_ret\n"; }
namespace S10 { class A { function m(): self { return $this; } } class B extends A { function m(): self { return $this; } } echo "self_ret\n"; }
namespace S11 { class A { function m(): self { return $this; } } class B extends A { function m(): static { return $this; } } echo "static_ret2\n"; }
namespace S12 { interface I { function m(int $x): string; } class B implements I { function m(int|float $x, $y = 5): string { return ""; } } echo "iface_ok\n"; }
namespace S13 { class P {} class A { function m(P $x) {} } class B extends A { function m(p $x) {} } echo "case_class\n"; }
namespace S14 { class A { function m(Foo $x) {} } class B extends A { function m(foo $x) {} } echo "unknown_same\n"; }
namespace S15 { class A { function m(): iterable { return []; } } class B extends A { function m(): array { return []; } } echo "iterable_ret\n"; }
namespace S16 { class A { function m(array $x) {} } class B extends A { function m(iterable $x) {} } echo "iterable_param\n"; }
namespace S17 { class A { function m(): bool { return true; } } class B extends A { function m(): false { return false; } } echo "false_ret\n"; }
namespace S18 { class A { function __construct(int $x) {} } class B extends A { function __construct(string $x) {} } echo "ctor_param\n"; }
namespace S19 { class A { private function m(int $x) {} } class B extends A { function m(string $x) {} } echo "private_param\n"; }
namespace S20 { interface I { function m(int $x); } interface J { function m(string $x); } class B implements I, J { function m(int|string $x) {} } echo "iface_two\n"; }
namespace S21 { interface I {} interface J {} class A { function m(I&J $x) {} } class B extends A { function m(I $x) {} } echo "inter_param\n"; }
namespace S22 { class A { public int|string $p = 0; } class B extends A { public string|int $p = 0; } echo "prop_union_order\n"; }
namespace S23 { class A { public ?int $p = 0; } class B extends A { public int|null $p = 0; } echo "prop_nullable\n"; }
namespace S24 { class A { function m(int $x) {} } class B extends A { function m(int $y) {} } echo "param_name\n"; }
namespace { echo "ran\n"; }
