-- Host-side Mode 7 test driver. All contact, acceleration, boost, timer and
-- steering physics remain in the 65C816 cartridge. The pilot reads the road
-- actually uploaded to VRAM, not the generator's theoretical centreline.
local auto_last_f, auto_last_mask = -1, 0
local auto_buttons = {"a","b","x","y","l","r","start","select","up","down","left","right"}
local function rd(a) return emu.read(a, emu.memType.snesWorkRam) end
local function word(a) return rd(a)+256*rd(a+1) end
local function center_at(distance)
    -- Mode 7 map is in the low bytes of interleaved VRAM words.
    -- The compiled track's left curb (tile 3) is four tiles left of centre.
    local row=127-math.floor(distance/8)
    for x=55,64 do
        local addr=2*(row*128+x)
        if emu.read(addr,emu.memType.snesVideoRam)==3 then
            local middle=x+4
            return middle*8+4,emu.read(2*(row*128+middle),emu.memType.snesVideoRam)
        end
    end
end
local function decide(f)
    local state=rd(0)
    if state==0 then return f>=20 and f%8==0 and 64 or 0 end
    if state~=1 then return 0 end
    local x,d,speed,finish=word(0x10),word(0x18),rd(0x90),word(0x9B)
    if d>=finish or finish>=1024 or finish<248 then return 0 end
    local center,tile=center_at(d)
    if not center then return 0 end -- map upload not yet visible
    local target=center
    -- Anticipate shallow bends but stay on the cyan boost strip when crossing it.
    local next_center=center_at(math.min(finish-1,d+math.max(8,speed*3)))
    if next_center and tile~=7 then target=(center+next_center)/2 end
    local mask=1 -- A = throttle
    if math.abs(x-center)>26 and speed>2 then mask=8 end -- Y = brake/recover
    if x<target-1 then mask=mask+2048
    elseif x>target+1 then mask=mask+1024 end
    return mask
end
local function auto_apply(inp,f)
    if f~=auto_last_f then
        auto_last_f,auto_last_mask=f,decide(f)
        if auto_last_mask~=0 then
            auto_records[#auto_records+1]="["..f..","..auto_last_mask.."]"
        end
    end
    for i,b in ipairs(auto_buttons) do inp[b]=math.floor(auto_last_mask/2^(i-1))%2==1 end
end
