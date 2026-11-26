<?php
namespace A;
echo "  ns_a: [", __NAMESPACE__, "] ", f(), " ", Z::class, " (same namespace as main, own use list)\n";
function af() { return __FUNCTION__; }
