package
{
   import flash.external.ExternalInterface;
   import flash.events.Event;
   import flash.utils.getDefinitionByName;

   /** ZM-Container session bridge for the official ZM5 document class. */
   public class ZmLinuxZm5Bridge extends zm5
   {
      private var applied:Boolean = false;

      public function ZmLinuxZm5Bridge()
      {
         super();
         if (ExternalInterface.available)
         {
            ExternalInterface.addCallback("zmLinuxApplySession",applySession);
            ExternalInterface.addCallback("zmLinuxReadChestState",readChestState);
         }
         if (stage) { installHostCallbacks(); }
         else { addEventListener(Event.ADDED_TO_STAGE,onAddedToStage); }
      }

      private function onAddedToStage(event:Event):void
      {
         removeEventListener(Event.ADDED_TO_STAGE,onAddedToStage);
         installHostCallbacks();
      }

      private function installHostCallbacks():void
      {
         try
         {
            Object(this).setHold({
               showLogPanel: applySession,
               userLogOut: function():void { notify("zmLinux.userLogOut"); }
            });
            notify("zmLinux.hostReady");
         }
         catch (error:*)
         {
            notify("zmLinux.hostError","造梦西游5宿主初始化失败：" + error);
         }
      }

      public function applySession():Boolean
      {
         if (applied)
         {
            return true;
         }
         try
         {
            var values:Object = loaderInfo.parameters;
            var logData:Object = createLogData(values);
            Object(this).setHold({
               isLog: logData,
               payMoney_As3: function(value:*):void { notify("zmLinux.payMoney",value); },
               userLogOut: function():void { notify("zmLinux.userLogOut"); }
            });
            dispatchLogin(logData);
            applied = true;
            notify("zmLinux.sessionApplied");
            return true;
         }
         catch (error:*)
         {
            notify("zmLinux.hostError","造梦西游5会话注入失败：" + error);
            return false;
         }
      }

      // Read only: inspect client objects, never send a request, create a
      // monster, trigger a death check or change server-owned reward records.
      public function readChestState():String
      {
         try
         {
            var battleClass:Object = getDefinitionByName("viewers.container.BattleMapBase");
            var battle:Object = battleClass.Ins;
            if (!battle || battle.Deleted) { return "inactive"; }
            var config:Object = battle.levInfo;
            if (!config) { return "inactive"; }
            var map:String = String(config.mapURL);
            if (map.indexOf("xieWukong_") != 0)
            {
               return "inactive";
            }
            var managerClass:Object = getDefinitionByName("com.wdcgame.engine.managers.ManCreateManager");
            var manager:Object = managerClass.getIns();
            return "Chest state: level=" + int(config.id) +
               " mode=" + (map == "xieWukong_hard_01" ? "nightmare" : "normal") +
               " boss100=" + birthState(manager,100,false) +
               " boss101=" + birthState(manager,101,false) +
               " chest1=" + birthState(manager,1,true);
         }
         catch (error:*)
         {
            // Do not print the exception: it may contain unrelated game data.
            return "unavailable";
         }
      }

      private function birthState(manager:Object,id:int,chest:Boolean):String
      {
         var birth:Object = manager.getMonsterBirthVo(id);
         if (!birth) { return "missing"; }
         var objects:Object = birth.createdMonsters;
         var created:int = objects ? objects.length : 0;
         var dead:int = 0;
         var deleted:int = 0;
         var visible:int = 0;
         var attached:int = 0;
         for (var i:int = 0; i < created; ++i)
         {
            var object:Object = objects[i];
            if (!object) { continue; }
            if (object.isDie) { ++dead; }
            if (object.deleted) { ++deleted; }
            if (chest)
            {
               if (object.visible && object.alpha > 0) { ++visible; }
               if (object.stage) { ++attached; }
            }
         }
         var value:String = "created:" + created + "/" + int(birth.lifeTotal) +
            ",dead:" + dead + ",deleted:" + deleted +
            ",triggered:" + Boolean(birth.hasTriggerByMonsterDie) +
            ",pending:" + int(birth.total);
         if (chest) { value += ",visible:" + visible + ",attached:" + attached; }
         return value;
      }

      private function createLogData(values:Object):Object
      {
         return {
            uid:Number(values.uid),
            name:String(values.username || ""),
            nickName:String(values.displayName || values.username || ""),
            gameId:Number(values.gameId)
         };
      }

      private function dispatchLogin(logData:Object):void
      {
         var eventClass:Class = getDefinitionByName("unit4399.events.SaveEvent") as Class;
         stage.dispatchEvent(new eventClass("logreturn",logData));
      }

      private function notify(name:String,value:*=null):void
      {
         if (ExternalInterface.available)
         {
            ExternalInterface.call(name,value);
         }
      }
   }
}
