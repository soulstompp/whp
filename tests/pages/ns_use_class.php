<?php
namespace A\B { class C { function n() { return static::class; } } class D extends C {} function f() { return __FUNCTION__; } const K = "A\\B\\K"; }
namespace A\B\C { function g() { return __FUNCTION__; } const L = "A\\B\\C\\L"; class E extends \A\B\C {} }
namespace X { use A\B\C; echo "1: ", (new C)->n(), " ", C::class, "\n"; }
namespace X { use A\B\C as Z; echo "2: ", (new Z)->n(), " ", Z::class, "\n"; }
namespace X { use \A\B\C; echo "3: ", C::class, " (leading backslash in use is allowed)\n"; }
namespace X { use A\B\C, A\B\D; echo "4: ", C::class, " ", D::class, "\n"; }
namespace X { use A\B; echo "5: ", B\C::class, " ", (new B\D)->n(), " (use as a prefix for a qualified class)\n"; }
namespace X { use A\B; echo "6: ", B\f(), " ", B\K, " (a class-import prefix also qualifies functions and constants)\n"; }
namespace X { use A\B\C; echo "7: ", C\g(), " ", C\L, " ", (new C\E)->n(), " (alias C is both a class and a prefix)\n"; }
namespace X { use A\B as Q; echo "8: ", Q\C::class, " ", Q\f(), "\n"; }
namespace X { use A\B\C; echo "9: ", c::class, " ", (new c)->n(), " (alias case-insensitive; ::class gives the use's spelling)\n"; }
namespace X { use a\b\c; echo "10: ", C::class, " ", (new C)->n(), "\n"; }
namespace X { use A\B\C as zz; echo "11: ", ZZ::class, " ", zz::class, "\n"; }
namespace X { use A\B\C; echo "12: ", \C::class, " ", namespace\C::class, " (fully qualified and namespace\\ ignore the use)\n"; }
namespace X { use A\B\C; $n = 'C'; echo "13: ", class_exists($n) ? 'y' : 'n', class_exists('A\B\C') ? 'y' : 'n', " (strings ignore the use)\n"; }
namespace X { use A\B\C; echo "15: ", (new C) instanceof C ? 'y' : 'n', "\n"; }
namespace X { use A\Nope; echo "16: ", Nope::class, " (use of a missing class is not an error)\n"; }
namespace X { use A\B\C; echo "17: ", f_exists(), "\n"; function f_exists() { return class_exists('X\C') ? 'y' : 'n'; } }
namespace X { use Exception; try { throw new Exception("m"); } catch (Exception $e) { echo "18: ", get_class($e), " ", $e->getMessage(), "\n"; } }
namespace X { use A\B\C; class Y extends C {} echo "19: ", (new Y)->n(), " ", get_parent_class(new Y), "\n"; }
namespace X { echo "20: ", C::class, " (the use in an earlier block of the same namespace does not reach here)\n"; }
namespace X { use A\B\C; echo "21: ", C::class, "\n"; use A\B\D; echo "    ", D::class, " (use after code)\n"; }
namespace X { use A\B\{C, D as DD}; echo "22: ", C::class, " ", DD::class, "\n"; }
namespace X { use A\{B\C, B\D,}; echo "23: ", C::class, " ", D::class, " (group with sub-namespaces and trailing comma)\n"; }
namespace X { use A\B\{C}; use A\B\C as C2; echo "24: ", C2::class, " (the same class twice under two aliases)\n"; }
namespace { use A\B\C; echo "25: ", C::class, " ", (new C)->n(), " (use in the global namespace)\n"; }
namespace X { use A\B\C as self2; echo "26: ", self2::class, "\n"; }
