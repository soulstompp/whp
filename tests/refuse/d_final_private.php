<?php
echo "before\n";
class A
{
    final private function m() {} // refused here
}
echo "after\n";
