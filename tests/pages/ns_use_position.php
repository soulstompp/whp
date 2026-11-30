<?php
namespace A { function f() { return "A\\f"; } const K = "A\\K"; class C {} }
namespace { function f() { return "\\f"; } const K = "\\K"; }
namespace X { echo "1: ", C::class, "\n"; use A\C; echo "2: ", C::class, " (a use applies from where it stands)\n"; }
namespace Y { echo "3: ", f(), "\n"; use function A\f; echo "4: ", f(), "\n"; }
namespace Z { echo "5: ", K, "\n"; use const A\K; echo "6: ", K, "\n"; }
namespace W { function g() { return C::class; } use A\C; echo "7: ", g(), " (a function body before the use)\n"; }
namespace V { function h() { return f(); } use function A\f; echo "8: ", h(), "\n"; }
