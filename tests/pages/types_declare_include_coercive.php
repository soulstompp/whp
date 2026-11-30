<?php
declare(strict_types=1);
require __DIR__ . '/inc/types_declare_coercive_inc.php';
// t() unwrapped: each case catches its own throw
echo "1: "; try { var_dump(i("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
