-- Host-side QA only. Read the native WRAM grid and entities; the sole input
-- to the game is a normal SNES controller. No RAM writes, fast-forward hacks,
-- invulnerability overrides, or injected stage transitions.
local auto_last_f, auto_last_mask, auto_max_hp = -1, 0, 0
local auto_buttons = {"a","b","x","y","l","r","start","select","up","down","left","right"}
local function rd(a) return emu.read(a, emu.memType.snesWorkRam) end
local function hasbit(n, bit) return math.floor(n / bit) % 2 == 1 end
local function rpg_decide(f)
    local state = rd(0)
    if state == 0 then return f >= 20 and f % 8 == 0 and 64 or 0 end
    if state == 2 or (state == 1 and rd(0x33) ~= 0) then
        return f % 8 == 0 and 1 or 0
    end
    if state ~= 1 then return 0 end
    auto_max_hp=math.max(auto_max_hp,rd(7))
    local w, room, px, py = rd(0x3D), rd(2), rd(0x10), rd(0x12)
    if w < 16 or w > 64 or w % 16 ~= 0 or room >= w/16 then return 0 end
    local x, y = room*16+math.floor((px+8)/16), math.floor((py+8)/16)
    if x >= w or y >= 14 then return 0 end
    local origin = y*w+x
    local grid, switch_needed = {}, false
    for p=0,w*14-1 do
        local t=rd(0x2000+p)
        grid[p]=t
        if t==18 then switch_needed=true end
    end
    local keys, owned, goal = rd(9), rd(0xA8), rd(0xA9)
    local relic_bits = {[21]=1,[22]=2,[23]=4}
    local function missing(t)
        local b=relic_bits[t]
        return b and hasbit(goal,b) and not hasbit(owned,b)
    end
    local relic_needed = false
    for _,b in ipairs({1,2,4}) do
        if hasbit(goal,b) and not hasbit(owned,b) then relic_needed=true end
    end
    local pickup_needed=rd(0x83)<rd(0x84)
    local key_cells,boss_cell,boss_x,boss_y,boss_room = {},nil,nil,nil,nil
    for e=0,15 do
        local kind=rd(0x0D00+e)
        if kind==7 or kind==5 then
            local er,ex,ey=rd(0x0D80+e),rd(0x0D10+e),rd(0x0D30+e)
            local cell=math.floor((ey+8)/16)*w+er*16+math.floor((ex+8)/16)
            if kind==7 then key_cells[cell]=true
            else boss_cell,boss_x,boss_y,boss_room=cell,ex,ey,er end
        end
    end
    -- Breadth-first over the actual room-crossing edges. At the right edge
    -- the native engine arrives at x=16 in the next room; at the left edge
    -- it arrives at x=224 in the previous room. Never assume x=0 is walkable.
    local function bfs(allow_door)
        local queue,dir,dist={origin},{[origin]=0},{[origin]=0}
        local function pass(p)
            local t=grid[p]
            return t and t~=1 and t~=2 and t~=13 and t~=17 and t~=25 and (t~=14 or allow_door)
        end
        local function add(p,n,d)
            if dir[n]==nil and pass(n) then
                dir[n]=p==origin and d or dir[p]
                dist[n]=dist[p]+1
                queue[#queue+1]=n
            end
        end
        local qi=1
        while qi<=#queue do
            local p=queue[qi];qi=qi+1
            local xx,yy=p%w,math.floor(p/w)
            local col=xx%16
            if col==15 then
                if xx+2<w and pass(p+1) then add(p,p+2,2048) end
            elseif xx+1<w then add(p,p+1,2048) end
            if col==1 then
                if xx>=17 and pass(p-1) and pass(p-2) then add(p,p-3,1024) end
            elseif col>1 then add(p,p-1,1024) end
            if yy>2 then add(p,p-w,256) end
            if yy<12 then add(p,p+w,512) end
        end
        return {queue=queue,dir=dir,dist=dist}
    end
    local function find(route,predicate)
        for _,p in ipairs(route.queue) do
            if predicate(p,grid[p]) then return p end
        end
    end
    local function target(route)
        if switch_needed then
            return find(route,function(_,t) return t==18 end),true
        elseif relic_needed then
            return find(route,function(_,t) return missing(t) end),false
        elseif pickup_needed then
            local p=find(route,function(_,t) return t==19 end)
            if p then return p,false end
            return find(route,function(_,t) return t==15 end),true
        elseif rd(0x0E)>0 and boss_cell then
            if boss_room==room and math.abs(boss_x-px)<23 and math.abs(boss_y-py)<23 then
                return origin,false
            end
            if route.dir[boss_cell]~=nil then return boss_cell,false end
            return find(route,function(p,_)
                return math.abs(p%w-boss_cell%w)<=1 and math.abs(math.floor(p/w)-math.floor(boss_cell/w))<=1
            end),false
        end
        return find(route,function(_,t) return t==10 end),false
    end
    local route=bfs(false)
    -- Only use a nearby shrine if health is low. Do not spend keys to heal.
    local p, interact
    if rd(7)<=2 and rd(7)<auto_max_hp then
        p=find(route,function(pos,t) return t==24 and route.dist[pos]<=4 end)
        interact=p~=nil
    end
    if not p then p,interact=target(route) end
    if not p and keys>0 then
        local alternate=bfs(true)
        local wanted,use=target(alternate)
        if wanted then route,p,interact=alternate,wanted,use end
    end
    if not p then
        -- Prefer actual keys to chests and avoid spending a key on an optional
        -- cache when the next required chamber is still locked.
        p=find(route,function(pos,_) return key_cells[pos] end)
        interact=false
        if not p then
            p=find(route,function(_,t) return t==15 end)
            interact=true
        end
    end
    local mask=0
    if p then
        mask=route.dir[p] or 0
        if p==origin and interact and f%8==0 then mask=mask+8 end
    end
    -- Sword at a human-scale pulse cadence; cast only when a boss is in
    -- close horizontal range ahead of our current facing, with actual MP.
    if f%10==0 then mask=mask+2 end
    if boss_room==room and boss_x and math.abs(boss_y-py)<11 and math.abs(boss_x-px)<=64
       and rd(8)>0 and hasbit(owned,1) and f%20==0
       and ((rd(0x2A)==0 and boss_x>=px) or (rd(0x2A)==1 and boss_x<px)) then
        mask=mask+1
    end
    return mask
end
local function auto_apply(inp,f)
    if f~=auto_last_f then
        auto_last_f,auto_last_mask=f,rpg_decide(f)
        if auto_last_mask~=0 then
            auto_records[#auto_records+1]="["..f..","..auto_last_mask.."]"
        end
    end
    for i,b in ipairs(auto_buttons) do inp[b]=hasbit(auto_last_mask,2^(i-1)) end
end
