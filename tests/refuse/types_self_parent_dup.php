<?php
class P {} class A extends P { function f(self|A $x) {} } // refused here
echo "ran\n";
