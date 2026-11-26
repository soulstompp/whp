<?php namespace A; function f(Exception $e) {} f(new \Exception); // refused here
