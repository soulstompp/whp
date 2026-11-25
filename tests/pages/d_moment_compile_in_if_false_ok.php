<?php
echo "before\n";
if (false) {
    abstract class A
    {
        abstract function m();
    }
}
echo "after\n";
