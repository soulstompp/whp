<?php
echo "before\n";
class P {
    function m(): iterable { return []; }
}
class C extends P {
    function m(): Missing { return []; }
}
