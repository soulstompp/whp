<?php
echo "before\n";
interface I extends I // refused here
{
}
echo "after\n";
