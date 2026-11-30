<?php
// line comment
# hash comment
/* block */
/** doc */
declare(strict_types=1);
// t() unwrapped: each case catches its own throw
function i(int $x) { return $x; }
echo "1: "; try { var_dump(i("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
