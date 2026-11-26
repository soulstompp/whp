<?php
require __DIR__ . '/inc/types_declare_strict_inc.php';
// t() unwrapped: each case catches its own throw
function i(int $x) { return $x; }
echo "1: "; try { var_dump(i("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
