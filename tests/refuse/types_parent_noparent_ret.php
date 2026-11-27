<?php
class P { function m(): parent { return $this; } } // refused here
echo "a\n";
var_dump((new P)->m());
