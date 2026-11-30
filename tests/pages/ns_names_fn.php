<?php
namespace { function f() { return "\\f"; } function only_global() { return "\\only_global"; } }
namespace A { function f() { return "A\\f"; } }
namespace A\B { function f() { return "A\\B\\f"; } }
namespace B { function f() { return "B\\f"; } }
namespace A { echo "1: ", f(), "\n"; }
namespace A { echo "2: ", B\f(), " (qualified is relative to the current namespace)\n"; }
namespace A { echo "3: ", \B\f(), "\n"; }
namespace A { echo "4: ", \f(), "\n"; }
namespace A { echo "5: ", namespace\f(), "\n"; }
namespace A { echo "6: ", namespace\B\f(), "\n"; }
namespace A { echo "7: ", only_global(), " (unqualified falls back to global)\n"; }
namespace A { echo "8: ", strlen("abc"), " (built-in by fallback)\n"; }
namespace C { echo "9: ", f(), " (C\\f missing: global f)\n"; }
namespace { echo "10: ", f(), " ", A\f(), " ", namespace\f(), "\n"; }
namespace A\B { echo "11: ", f(), " ", \A\f(), "\n"; }
namespace D { function strlen($s) { return "D\\strlen"; } echo "12: ", strlen("x"), " ", \strlen("x"), "\n"; }
namespace E { echo "13: ", strtoupper("e"), " ", \strtoupper("e"), "\n"; }
namespace A { echo "14: ", F(), " ", \a\b\F(), " (function names case-insensitive)\n"; }
namespace A { echo "15: ", ONLY_GLOBAL(), " (fallback is case-insensitive too)\n"; }
namespace I { if (true) { function late() { return "I\\late"; } } echo "24: ", late(), "\n"; }
namespace J { echo "25: ", \J\hoisted(), " (functions hoisted)\n"; function hoisted() { return __FUNCTION__; } }
namespace K { echo "26: ", function_exists('K\x') ? "y" : "n", function_exists('x') ? "y" : "n", "\n"; }
