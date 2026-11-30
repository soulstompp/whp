<?php
echo "before\n";
echo interface_exists('I', false) ? "I" : "-", interface_exists('J', false) ? "J" : "-", interface_exists('K', false) ? "K" : "-", "\n";
interface I {}
interface J extends I {}
interface K extends Countable {}
echo interface_exists('I', false) ? "I" : "-", interface_exists('J', false) ? "J" : "-", interface_exists('K', false) ? "K" : "-", "\n";
echo "after\n";
