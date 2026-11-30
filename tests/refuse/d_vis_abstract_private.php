<?php
echo "before\n";
abstract class A
{
    abstract private function m(); // refused here
}
echo "after\n";
