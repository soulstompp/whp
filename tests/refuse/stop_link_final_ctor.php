<?php
echo "before\n";
class P {
    final private function __construct() {}
}
class C extends P {
    function __construct() {}
}
