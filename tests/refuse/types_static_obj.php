<?php
class A { function f(): static|object { return $this; } } // refused here
echo "ran\n";
