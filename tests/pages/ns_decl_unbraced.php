<?php
namespace A;
echo "1: [", __NAMESPACE__, "]\n";
function f() { return __FUNCTION__; }
namespace B;
echo "2: [", __NAMESPACE__, "]\n";
echo "3: ", \A\f(), "\n";
function f() { return __FUNCTION__; }
echo "4: ", f(), "\n";
namespace A;
echo "5: ", f(), " (A reopened)\n";
namespace A\B;
echo "6: [", __NAMESPACE__, "] ", namespace\g(), "\n";
function g() { return __FUNCTION__; }
