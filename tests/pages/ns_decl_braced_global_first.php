<?php
namespace { function f() { return "g"; } echo "1: [", __NAMESPACE__, "] ", f(), "\n"; }
namespace A { echo "2: ", f(), " (fallback to global f)\n"; }
namespace { echo "3: ", f(), "\n"; }
