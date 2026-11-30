<?php
echo "before\n";
interface I
{
    final function m(); // refused here
}
echo "after\n";
