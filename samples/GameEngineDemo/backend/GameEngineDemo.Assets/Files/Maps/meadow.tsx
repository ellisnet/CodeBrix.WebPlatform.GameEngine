<?xml version="1.0" encoding="UTF-8"?>
<tileset version="1.10" tiledversion="1.10.2" name="meadow" tilewidth="16" tileheight="16" tilecount="8" columns="4">
 <image source="maptiles.png" width="64" height="32"/>
 <tile id="0">
  <properties>
   <property name="collision" value="blocking"/>
  </properties>
 </tile>
 <tile id="1">
  <properties>
   <property name="collision" value="blocking"/>
  </properties>
 </tile>
 <tile id="2">
  <properties>
   <property name="collision" value="blocking"/>
  </properties>
 </tile>
 <tile id="3">
  <properties>
   <property name="collision" value="trigger"/>
   <property name="kind" value="water"/>
  </properties>
  <animation>
   <frame tileid="3" duration="400"/>
   <frame tileid="1" duration="100"/>
  </animation>
 </tile>
 <tile id="6">
  <properties>
   <property name="collision" value="trigger"/>
   <property name="kind" value="coin"/>
  </properties>
 </tile>
</tileset>
