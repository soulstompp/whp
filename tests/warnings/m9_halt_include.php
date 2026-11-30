<?php
echo "a\n";
var_dump(include 'inc/m9_halt.php');
echo m9_halt(), "\n";
try {
    echo __COMPILER_HALT_OFFSET__, "\n";
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
__halt_compiler() ?>
data after a close tag
