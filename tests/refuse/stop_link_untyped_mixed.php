<?php
echo "before\n";
class P {
    function m(): mixed { return 1; }
}
class C extends P {
    function m() { return 1; }
}
