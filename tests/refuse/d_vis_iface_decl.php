<?php
echo "before\n";
interface I
{
    protected function m(); // refused here
}
echo "after\n";
