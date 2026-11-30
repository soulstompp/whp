<?php
echo "a\n";
class C
{
    public function __construct(
        final public int $x = 1, // refused here
    ) {
    }
}
echo (new C)->x, "\n";
