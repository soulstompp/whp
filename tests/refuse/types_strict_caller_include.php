<?php
// uncaught: the call is strict, the function coercive; PHP names both files
declare(strict_types=1);
require __DIR__ . "/inc/types_coercive_defs_inc.php";
echo "a\n";
var_dump(cd_i("5"));
echo "b\n";
