import React, { useEffect, useState } from "react";
import { Text, View } from "react-native";
import { dispatchCoreMcp, getLayer2Handshake, type NativeCoreBuild } from "expo-core-bridge";

declare const CoreBuildNative: NativeCoreBuild;

export default function App() {
  const [handshake, setHandshake] = useState<number | null>(null);
  const [stateResp, setStateResp] = useState("pending");

  useEffect(() => {
    setHandshake(getLayer2Handshake(CoreBuildNative));
    dispatchCoreMcp(CoreBuildNative, "boot-token", "tools/call", {
      name: "query_state",
      arguments: { key: "profile" },
    })
      .then((res) => setStateResp(JSON.stringify(res)))
      .catch((err) => setStateResp(String(err)));
  }, []);

  return (
    <View style={{ padding: 24 }}>
      <Text>Layer 2 handshake: {handshake ?? "loading"}</Text>
      <Text>Layer 1 response: {stateResp}</Text>
    </View>
  );
}
