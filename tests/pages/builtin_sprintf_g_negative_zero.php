<?php
// sprintf: %g and %G keep the sign of a negative zero; %e and %f drop it.
foreach (['%g', '%G', '%+g', '%5g', '%-5g|', '%05g', '%.3g', '%e', '%E', '%f', '%.1F', '%+f', '%s', '%d'] as $f) {
    foreach ([-0.0, 0.0, "-0", "-0.0", -1.5e-320] as $v) {
        echo $f, ' ', var_export($v, true), ' [', sprintf($f, $v), "]\n";
    }
}
