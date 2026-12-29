-- Read-only native run-and-gun QA pilot. All movement, collection,
-- projectile collision, guardian phases and extraction are cartridge logic.
-- Only normal controller inputs are recorded.
local auto_last_f, auto_last_mask = {-1,-1},{0,0}
local auto_buttons={"a","b","x","y","l","r","start","select","up","down","left","right"}
local function rd(a) return emu.read(a,emu.memType.snesWorkRam) end
local function word(a) return rd(a)+256*rd(a+1) end
local map, stage, ready = {},-1,0
local waypoints, targets, last_positions, stalled = {},{},{},{}
local function pass(p,w)
    if p<0 or p>=w*16 then return false end
    local t=map[p]
    return t and t~=1 and t~=2 and t~=3 and t~=13 and t~=17
end
local function first_step(origin,destination,w,bottom)
    if origin==destination then return destination end
    local q,first={origin},{[origin]=origin}
    local n=1
    while n<=#q do
        local p=q[n];n=n+1
        local x,y=p%16,math.floor(p/16)
        local function push(r)
            if first[r]==nil and math.floor(r/16)<=bottom and pass(r,w) then
                first[r]=p==origin and r or first[p]
                q[#q+1]=r
            end
        end
        push(p-16)
        if x>1 then push(p-1) end
        if x<14 then push(p+1) end
        if y<bottom then push(p+16) end
        if first[destination]~=nil then return first[destination] end
    end
end
local function decide(f,player)
    local state=rd(0)
    if state==0 then
        if rg_auto_veteran and rd(0xE2)==0 then
            return player==1 and f>=20 and f%8==0 and 128 or 0
        end
        return ((rg_auto_coop and player==2) or (not rg_auto_coop and player==1)) and f>=20 and f%8==0 and 64 or 0
    end
    if state~=1 then return 0 end
    if player==2 and rd(0xC3)==0 then return 0 end
    if player==1 and rd(0x06)==0 then return 0 end
    local w,level=rd(0x3D),rd(1)
    if w<32 or w>128 then return 0 end
    if level~=stage then
        -- The level index changes before forced-blank map upload finishes.
        -- Wait for the native transition, rather than caching the previous
        -- stage's partially overwritten world grid.
        stage=level;ready=f+8;map={};waypoints={};targets={};last_positions={};stalled={}
    end
    if f<ready then return 0 end
    if next(map)==nil then
        for p=0,w*16-1 do map[p]=rd(0x2000+p) end
    end
    local cam=word(0x1A)
    local px,py=rd(player==1 and 0x10 or 0xC0),rd(player==1 and 0x12 or 0xC1)
    local weapon=player==1 and 0xCA or 0xC8
    local aimx,aimy=player==1 and 0xB7 or 0xC6,player==1 and 0xB8 or 0xC7
    local wy=cam+py
    local pos=wy*256+px
    if last_positions[player]==pos then stalled[player]=(stalled[player] or 0)+1 else stalled[player]=0 end
    last_positions[player]=pos
    if stalled[player]==30 then
        -- Refresh stale route waypoints from live WRAM. Never alter game RAM.
        for p=0,w*16-1 do map[p]=rd(0x2000+p) end
        waypoints[player]=nil
        stalled[player]=0
    end
    local x,y=math.floor((px+8)/16),math.floor((wy+8)/16)
    local origin=y*16+x
    local bottom=math.min(w-1,math.floor((cam+207)/16))
    local dest=nil
    if rd(0x83)<rd(0x84) then
        -- Southmost remaining required core first; native camera will wait
        -- before a missed core leaves the accessible area.
        for p=w*16-1,0,-1 do
            if map[p]==19 then
                if rd(0x2000+p)==19 then dest=p;break else map[p]=0 end
            end
        end
    end
    if not dest and rd(0x0E)>0 then
        for e=0,15 do
            if rd(0x0D00+e)==5 then
                local ex,ey=rd(0x0D10+e),rd(0x0D30+e)+256*rd(0x0D80+e)
                -- A guardian just north of the camera is not yet an active
                -- target, even if world-space range is otherwise correct.
                if ey>=cam and ey-cam<192 and math.abs(px-ex)<=10 and wy>=ey+48 and wy<=ey+104 then
                    local mask=1
                    if rd(weapon)~=2 and f%4==0 then mask=mask+8 end
                    if rd(aimy)~=255 or rd(aimx)~=0 then mask=mask+256 end
                    return mask
                end
                local lane=math.floor((ex+8)/16)
                local row=math.min(w-2,math.floor((ey+80)/16))
                dest=row*16+lane
                if not pass(dest,w) then dest=nil end
                break
            end
        end
    end
    if not dest then
        for p=0,w*16-1 do if map[p]==10 then dest=p;break end end
    end
    if not dest then return 0 end
    if targets[player]~=dest then targets[player]=dest;waypoints[player]=nil end
    local waypoint=waypoints[player]
    local mask=1 -- A always attacks along the actual facing.
    if rd(weapon)~=2 and f%4==0 then mask=mask+8 end
    if waypoint then
        local tx,ty=(waypoint%16)*16,math.floor(waypoint/16)*16
        if math.abs(px-tx)<=1 and math.abs(wy-ty)<=1 then waypoint=nil end
    end
    if not waypoint then waypoint=first_step(origin,dest,w,bottom) end
    waypoints[player]=waypoint
    if not waypoint then return mask end
    local tx,ty=(waypoint%16)*16,math.floor(waypoint/16)*16
    -- Align to the current lane before crossing a wall aperture; similarly
    -- align the longitudinal coordinate before traversing horizontally.
    local delta_x,delta_y=tx-px,ty-wy
    if math.abs(delta_x)>1 then
        if delta_x<0 then mask=mask+1024 else mask=mask+2048 end
    elseif math.abs(delta_y)>1 then
        if delta_y<0 then mask=mask+256 else mask=mask+512 end
    end
    return mask
end
local function apply_player(inp,f,player,records)
    if f~=auto_last_f[player] then
        auto_last_f[player],auto_last_mask[player]=f,decide(f,player)
        if auto_last_mask[player]~=0 then records[#records+1]="["..f..","..auto_last_mask[player].."]" end
    end
    for i,b in ipairs(auto_buttons) do inp[b]=math.floor(auto_last_mask[player]/2^(i-1))%2==1 end
end
local function auto_apply(inp,f)
    apply_player(inp,f,1,auto_records)
end
local function auto_apply2(inp,f)
    if rg_auto_coop then apply_player(inp,f,2,auto_records2) end
end
