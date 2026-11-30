<?php
var_dump(defined('__COMPILER_HALT_OFFSET__'));
var_dump(define('__COMPILER_HALT_OFFSET__', 1));
var_dump(define('__COMPILER_HALT_OFFSET__1', 2));
var_dump(define('__compiler_halt_offset__', 3));
var_dump(constant('__compiler_halt_offset__'));
var_dump(error_get_last()['message']);
const __COMPILER_HALT_OFFSET__ = 4;
echo "after const\n";
try {
    var_dump(constant('__COMPILER_HALT_OFFSET__'));
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
echo __COMPILER_HALT_OFFSET__;
