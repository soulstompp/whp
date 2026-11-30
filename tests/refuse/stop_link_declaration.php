<?php
echo "before\n";
class P {
    function m(int|string &$a, $b = 'a long default', $c = [1], ?P $d = null, $e = true, $f = -1.5): ?static { return null; }
}
class C extends P {
    function m(int|string &$a, $b = 'x'): ?static { return null; }
}
