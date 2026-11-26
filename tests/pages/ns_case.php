<?php
namespace aB { function Fu() { return __FUNCTION__ . "|" . __NAMESPACE__; } const Kk = "aB\\Kk"; }
namespace AB { function g() { return __FUNCTION__ . "|" . __NAMESPACE__; } }
namespace { echo "1: ", \AB\FU(), " ", \ab\fu(), " (declared spellings print)\n"; }
namespace { echo "2: ", \AB\g(), " (each block prints its own spelling of the namespace)\n"; }
namespace { echo "4: ", \AB\Kk, " ", \ab\Kk, " ", \defined('ab\Kk') ? 'y' : 'n', \defined('aB\kk') ? 'y' : 'n', " (constant: namespace part folds, last part does not)\n"; }
namespace { echo "9: ", \PHP_EOL === "\n" ? "eol" : "", " ", \defined('php_eol') ? 'y' : 'n', " ", \defined('E_ALL') ? 'y' : 'n', "\n"; }
namespace { echo "10: ", \TRUE ? 'T' : '', \True ? 'T' : '', \true ? 'T' : '', " ", var_export(\NULL, true), "\n"; }
namespace ab { echo "11: ", TRUE ? 'T' : '', NuLL ?? 'null', " (true/null in a namespace, any case)\n"; }
namespace ab { echo "12: ", __namespace__, " ", __Namespace__, " (magic constants are case-insensitive)\n"; }
