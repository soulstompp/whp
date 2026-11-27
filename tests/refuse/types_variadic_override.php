<?php
class P { function m(...$a) {} }
class C extends P { function m($a = 1, ...$b) {} } // refused here
echo "x";
