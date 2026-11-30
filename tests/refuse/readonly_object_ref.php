<?php
// A reference to a readonly property that holds an object: PHP makes it to a copy of the
// property's value, which leaves the property as it is.
class Test {
    public readonly object $prop;
    public function __construct(object $prop) { $this->prop = $prop; }
}
$test = new Test(new stdClass);
echo "before\n";
$ref =& $test->prop; // refused here
$ref = new stdClass;
var_dump($test->prop);
