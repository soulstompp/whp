<?php
namespace A { function f() { return __FUNCTION__; } function g() { return __FUNCTION__; } const K = "A\\K"; const L = "A\\L"; function count($x) { return "A\\count"; } const PHP_EOL = "[A eol]"; }
namespace A\B { function h() { return __FUNCTION__; } const M = "A\\B\\M"; }
namespace X { use function A\f; echo "1: ", f(), "\n"; }
namespace X { use function A\f as ff; echo "2: ", ff(), "\n"; }
namespace X { use function A\f, A\g; echo "3: ", f(), g(), "\n"; }
namespace X { use function A\{f, g as gg}; echo "4: ", f(), gg(), "\n"; }
namespace X { use const A\K; echo "5: ", K, "\n"; }
namespace X { use const A\K as KK, A\L; echo "6: ", KK, " ", L, "\n"; }
namespace X { use const A\{K, B\M}; echo "7: ", K, " ", M, "\n"; }
namespace X { use A\{function f, const K, B\C}; echo "8: ", f(), " ", K, " ", C::class, " (mixed group)\n"; }
namespace X { use function A\f; echo "9: ", F(), " (use function alias case-insensitive)\n"; }
namespace X { use function A\F; echo "10: ", f(), "\n"; }
namespace X { use function A\count; echo "11: ", count([1]), " ", \count([1]), " (use function may take a built-in's name)\n"; }
namespace { use function A\count; echo "12: ", count([1]), " ", \count([1]), "\n"; }
namespace { use const A\PHP_EOL; echo "13: ", PHP_EOL, \PHP_EOL; }
namespace X { use function A\f; echo "14: ", \f_ex('X\f'), \f_ex('f'), \f_ex('A\f'), " (function_exists ignores use function)\n"; }
namespace X { use function A\f; echo "15: ", namespace\f2(), "\n"; function f2() { return __FUNCTION__; } }
namespace X { use function A\B\h; echo "18: ", h(), "\n"; }
namespace X { use function A\f; echo "19: "; try { echo f\x; } catch (\Error $e) { echo $e->getMessage(), " (use function is no prefix)"; } echo "\n"; }
namespace { function f_ex($n) { return function_exists($n) ? 'y' : 'n'; } }
namespace X { use const A\K; echo "20: ", \defined('K') ? 'y' : 'n', \defined('X\K') ? 'y' : 'n', " (defined ignores use const)\n"; }
namespace X { use const a\K; echo "21: ", K, " (namespace part of a use const is case-insensitive)\n"; }
