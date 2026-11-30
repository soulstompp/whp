<?php
class A { function f(): static&I { return $this; } } // refused here
echo "ran\n";
