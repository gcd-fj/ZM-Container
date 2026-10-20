// Synthetic battle objects exercising the production bridge's read-only probe.
package {
    import flash.display.MovieClip;
    import viewers.container.BattleMapBase;
    import com.wdcgame.engine.managers.ManCreateManager;
    import com.wdcgame.engine.model.MonsterBirthVO;
    import com.wdcgame.engine.display.GameObject;
    public class ChestStateProbe extends MovieClip {
        public function ChestStateProbe() {
            var probe:ZmLinuxZm5Bridge = new ZmLinuxZm5Bridge();
            if (probe.readChestState() != "inactive") throw new Error("no battle");
            var scene:BattleMapBase = new BattleMapBase();
            BattleMapBase.Ins = scene;
            scene.levInfo = {id:500115,mapURL:"unrelated_private_data"};
            if (probe.readChestState() != "inactive") throw new Error("other map");
            var manager:ManCreateManager = ManCreateManager.getIns();
            for each (var mode:String in ["xieWukong_01","xieWukong_hard_01"]) {
                scene.levInfo.mapURL = mode;
                manager.reset();
                if (probe.readChestState().indexOf("chest1=missing") < 0) throw new Error("missing config");
                var first:MonsterBirthVO = new MonsterBirthVO(100);
                var second:MonsterBirthVO = new MonsterBirthVO(101);
                var chest:MonsterBirthVO = new MonsterBirthVO(1);
                manager.put(first);manager.put(second);manager.put(chest);
                first.spawn();
                var state:String = probe.readChestState();
                if (state.indexOf("chest1=created:0/1,dead:0,deleted:0,triggered:false,pending:1") < 0) throw new Error("unspawned");
                if (chest.hasTriggerByMonsterDie || chest.createdMonsters.length != 0 || chest.total != 1) throw new Error("probe changed unspawned state");
                first.createdMonsters[0].isDie = true;
                second.hasTriggerByMonsterDie = true;second.spawn();
                if (probe.readChestState().indexOf("boss101=created:1/1,dead:0") < 0) throw new Error("second boss");
                second.createdMonsters[0].isDie = true;
                chest.hasTriggerByMonsterDie = true;chest.spawn();
                var box:GameObject = chest.createdMonsters[0];
                addChild(box);
                state = probe.readChestState();
                if (state.indexOf("chest1=created:1/1,dead:0,deleted:0,triggered:true,pending:0,visible:1,attached:1") < 0) throw new Error("created "+state);
                if (probe.readChestState() != state || box.isDie || box.deleted || chest.total != 0) throw new Error("probe changed spawned state");
                box.visible = false;
                if (probe.readChestState().indexOf("visible:0,attached:1") < 0) throw new Error("hidden");
                box.visible = true;box.isDie=true;box.deleted=true;removeChild(box);
                if (probe.readChestState().indexOf("chest1=created:1/1,dead:1,deleted:1,triggered:true,pending:0,visible:1,attached:0") < 0) throw new Error("destroyed history");
                scene.Deleted = true;
                if (probe.readChestState() != "inactive") throw new Error("deleted scene");
                scene.Deleted = false;
            }
            scene.levInfo = null;
            if (probe.readChestState() != "inactive") throw new Error("not ready");
            scene.levInfo = {id:500115,mapURL:"xieWukong_hard_01"};
            manager.failLookup = true;
            if (probe.readChestState() != "unavailable") throw new Error("exception privacy");
            manager.failLookup = false;
            trace("CHEST_STATE_PROBE_OK");
        }
    }
}
package viewers.container {
    public class BattleMapBase {
        public static var Ins:BattleMapBase;
        public var Deleted:Boolean = false;
        public var levInfo:Object;
    }
}
package com.wdcgame.engine.display {
    import flash.display.Sprite;
    public class GameObject extends Sprite {
        public var isDie:Boolean = false;
        public var deleted:Boolean = false;
    }
}
package com.wdcgame.engine.model {
    import com.wdcgame.engine.display.GameObject;
    public class MonsterBirthVO {
        public var id:int;
        public var lifeTotal:int = 1;
        public var total:int = 1;
        public var hasTriggerByMonsterDie:Boolean = false;
        public var createdMonsters:Vector.<GameObject> = new Vector.<GameObject>();
        public function MonsterBirthVO(id:int) { this.id=id; }
        public function spawn():void { createdMonsters.push(new GameObject());total=0; }
    }
}
package com.wdcgame.engine.managers {
    import flash.utils.Dictionary;
    import com.wdcgame.engine.model.MonsterBirthVO;
    public class ManCreateManager {
        private static var instance:ManCreateManager = new ManCreateManager();
        private var births:Dictionary = new Dictionary();
        public var failLookup:Boolean = false;
        public static function getIns():ManCreateManager { return instance; }
        public function put(birth:MonsterBirthVO):void { births[birth.id]=birth; }
        public function reset():void { births=new Dictionary(); }
        public function getMonsterBirthVo(id:int):MonsterBirthVO {
            if (failLookup) throw new Error("private_sentinel");
            for each (var birth:MonsterBirthVO in births) if (birth.id==id) return birth;
            return null;
        }
    }
}
