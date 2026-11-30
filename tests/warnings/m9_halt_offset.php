<?php
namespace A;

class C {
    const X = __COMPILER_HALT_OFFSET__;
}
function f($a = \__COMPILER_HALT_OFFSET__) {
    return $a;
}
echo __COMPILER_HALT_OFFSET__, " ", C::X, " ", f(), "\n";
var_dump(constant('__COMPILER_HALT_OFFSET__'));
var_dump(define('A\__COMPILER_HALT_OFFSET__', 2), \A\__COMPILER_HALT_OFFSET__);
echo "end\n";
__HALT_COMPILER ( /* the data */ ) ;
data that is never run <?php echo "no\n"; ?>
and more
