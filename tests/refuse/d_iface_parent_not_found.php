<?php
echo "before\n";
interface J extends Nope // refused here
{
}
echo "after\n";
