<?php
echo "before\n";
interface Nope {}
interface J extends Nope
{
}
echo "after\n";
