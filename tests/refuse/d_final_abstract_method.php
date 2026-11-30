<?php
echo "before\n";
abstract class A
{
    final abstract function m(); // refused here
}
echo "after\n";
