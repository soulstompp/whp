<?php
echo "before\n";
class A
{
    final private function __construct() {}
}
echo "after\n";
