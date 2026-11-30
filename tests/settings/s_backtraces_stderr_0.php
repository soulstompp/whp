<?php
echo "backtraces ", ini_get('fatal_error_backtraces'), "\n";
class C {
    static function s($a, $b) { trigger_error("a <b> & \"q\"", E_USER_ERROR); echo "not reached\n"; }
    function i($x) { self::s([1, 2], "<i>&amp;</i>"); }
}
function g() { (new C)->i(2.5); }
try { g(); } finally { echo "finally not run\n"; }
