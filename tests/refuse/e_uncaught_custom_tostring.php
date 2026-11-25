<?php
class Loud extends Exception { function __toString(): string { return "LOUD TOSTRING"; } }
throw new Loud("quiet message"); // refused here
