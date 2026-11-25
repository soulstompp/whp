<?php
echo "before\n";
interface I
{
    abstract function m(); // refused here
}
echo "after\n";
