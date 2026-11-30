<?php
namespace { const K = "\\K"; const ONLY_G = "\\ONLY_G"; }
namespace A { const K = "A\\K"; }
namespace A\B { const K = "A\\B\\K"; }
namespace A { echo "1: ", K, "\n"; }
namespace A { echo "2: ", B\K, "\n"; }
namespace A { echo "3: ", \K, " ", \A\K, "\n"; }
namespace A { echo "4: ", namespace\K, " ", namespace\B\K, "\n"; }
namespace A { echo "5: ", ONLY_G, " (unqualified constant falls back to global)\n"; }
namespace A { echo "6: ", PHP_INT_SIZE, " ", E_ALL, " ", M_PI, "\n"; }
namespace A { echo "7: ", \a\K, " ", \A\b\K, " (namespace part case-insensitive)\n"; }
namespace A { var_dump(TRUE, \true, null, NULL); echo "8 above\n"; }
namespace C { echo "10: ", K, " (C\\K missing: global K)\n"; }
namespace D { const PHP_EOL = "[D eol]"; echo "11: ", PHP_EOL, \PHP_EOL; }
namespace D { const INF = "D\\INF"; echo "12: ", INF, " ", \INF, "\n"; }
namespace E { const X = 1, Y = X + 1; echo "13: ", Y, "\n"; }
namespace E { const Z = \A\K . "+" . K; echo "14: ", Z, "\n"; }
namespace E { const ARR = [K, X]; echo "15: ", implode(",", ARR), "\n"; }
namespace F { class C { const N = K; } echo "16: ", C::N, " (class constant expression resolves in namespace)\n"; }
namespace F { function d($x = K) { return $x; } echo "17: ", d(), " (default value resolves in namespace)\n"; }
