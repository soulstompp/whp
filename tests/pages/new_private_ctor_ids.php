<?php
// new on a class whose constructor the calling code may not reach: PHP makes the object, then
// the Error, then lets the object go, so the Error takes the id after the object's and the
// object's id is free again once it is thrown.
class Shut {
    private function __construct() {}
    public static function open() { return new Shut(); }
}
class Guarded {
    protected function __construct() {}
}
function ids() {
    $a = new stdClass();
    $b = new stdClass();
    $c = new stdClass();
    $d = new stdClass();
    return spl_object_id($a) . ',' . spl_object_id($b) . ',' . spl_object_id($c) . ',' . spl_object_id($d);
}
echo ids(), "\n";
try {
    new Shut();
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), ' #', spl_object_id($e), ' ', ids(), "\n";
}
echo ids(), "\n";
try {
    new Guarded();
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), ' #', spl_object_id($e), ' ', ids(), "\n";
}
$e = null;
echo ids(), "\n";
$s = Shut::open();
echo spl_object_id($s), ' ', ids(), "\n";
