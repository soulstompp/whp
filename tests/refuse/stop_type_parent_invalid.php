<?php
echo "before\n";
class P {}
class C extends P {
    function f(\Parent $x) {}
}
