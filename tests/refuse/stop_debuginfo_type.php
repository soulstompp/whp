<?php
echo "before\n";
class C {
    function __debugInfo(): array|int { return []; }
}
