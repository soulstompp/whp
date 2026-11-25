<?php
echo "before\n";
class C
{
    private function __get($n) { return 1; } // refused here
}
echo "after\n";
