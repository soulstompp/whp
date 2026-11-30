<?php
class A { function f(): static&I { return $this; } }
echo "ran\n";
