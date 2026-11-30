<?php
class A { function m(): void {} }
class B extends A { function m(): int { return 1; } }
echo "ran\n";
