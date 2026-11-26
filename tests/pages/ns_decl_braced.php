<?php
namespace A { echo "1: [", __NAMESPACE__, "]\n"; }
namespace A\B { echo "2: [", __NAMESPACE__, "]\n"; }
namespace { echo "3: [", __NAMESPACE__, "]\n"; }
namespace A { function f() { return __FUNCTION__; } echo "4: ", f(), "\n"; }
namespace A { echo "5: ", f(), " (same namespace reopened)\n"; }
namespace { echo "6: ", A\f(), "\n"; }
namespace Foo { function f() { return __NAMESPACE__; } } namespace { echo "7: ", Foo\f(), "\n"; }
namespace fOO { echo "8: ", f(), " [", __NAMESPACE__, "] (namespace names case-insensitive)\n"; }
namespace { echo "9: ", \FOO\F(), "\n"; }
namespace { $x = 1; } namespace { echo "10: ", $x, " (variables are not namespaced)\n"; }
namespace A { const K = "ka"; } namespace { echo "11: ", A\K, "\n"; }
namespace A { class C { function n() { return __CLASS__ . " " . __METHOD__ . " " . __FUNCTION__; } } } namespace { echo "12: ", (new A\C)->n(), "\n"; }
namespace A\B\C { echo "13: [", __NAMESPACE__, "]\n"; }
namespace X { const K = "xk"; echo "14: [", namespace\K, "]\n"; }
namespace { echo "15: [", namespace\PHP_INT_SIZE, "]\n"; }
namespace { function g() { return "global g"; } echo "16: ", namespace\g(), "\n"; }
