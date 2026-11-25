<?php
echo "before\n";
if (false) {
    abstract class A
    {
        abstract function m() {} // refused here
    }
}
echo "after\n";
