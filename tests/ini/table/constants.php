<?php
// Each constant a php.ini reads as something other than its own name, as its hex.
foreach (get_defined_constants() as $k => $v) {
    $c = get_cfg_var("c.$k");
    if ($c !== false && $c !== $k) {
        echo "C\t$k\t", bin2hex($c), "\n";
    }
}
echo "end\n";
