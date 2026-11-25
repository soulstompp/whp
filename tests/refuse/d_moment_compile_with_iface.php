<?php
echo "before\n";
interface I {}
class C implements I
{
    abstract function m(); // refused here
}
echo "after\n";
