use super::*;

/// A registration and a sign-in with it, in hex.
struct Vector {
    challenge: &'static str,
    client_data: &'static str,
    attestation: &'static str,
    sign_in_challenge: &'static str,
    sign_in_client_data: &'static str,
    authenticator_data: &'static str,
    signature: &'static str,
}

// WebAuthn Level 3, section 16: 16.2, 16.3, 16.4, 16.5, 16.6 and 16.10.
const NONE: Vector = Vector {
    challenge: "00c30fb78531c464d2b6771dab8d7b603c01162f2fa486bea70f283ae556e130",
    client_data: "7b2274797065223a22776562617574686e2e637265617465222c226368616c6c656e6765223a22414d4d507434557878475453746e63647134313759447742466938767049612d7077386f4f755657345441222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73652c22657874726144617461223a22636c69656e74446174614a534f4e206d617920626520657874656e6465642077697468206164646974696f6e616c206669656c647320696e20746865206675747572652c207375636820617320746869733a20426b5165446a646354427258426941774a544c453551227d",
    attestation: "a363666d74646e6f6e656761747453746d74a068617574684461746158a4bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b559000000008446ccb9ab1db374750b2367ff6f3a1f0020f91f391db4c9b2fde0ea70189cba3fb63f579ba6122b33ad94ff3ec330084be4a5010203262001215820afefa16f97ca9b2d23eb86ccb64098d20db90856062eb249c33a9b672f26df61225820930a56b87a2fca66334b03458abf879717c12cc68ed73290af2e2664796b9220",
    sign_in_challenge: "39c0e7521417ba54d43e8dc95174f423dee9bf3cd804ff6d65c857c9abf4d408",
    sign_in_client_data: "7b2274797065223a22776562617574686e2e676574222c226368616c6c656e6765223a224f63446e55685158756c5455506f334a5558543049393770767a7a59425039745a63685879617630314167222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73657d",
    authenticator_data: "bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b51900000000",
    signature: "3046022100f50a4e2e4409249c4a853ba361282f09841df4dd4547a13a87780218deffcd380221008480ac0f0b93538174f575bf11a1dd5d78c6e486013f937295ea13653e331e87",
};
const PACKED_SELF: Vector = Vector {
    challenge: "7869c2b772d4b58eba9378cf8f29e26cf935aa77df0da89fa99c0bdc0a76f7e5",
    client_data: "7b2274797065223a22776562617574686e2e637265617465222c226368616c6c656e6765223a2265476e4374334c55745936366b336a506a796e6962506b31716e666644616966715a774c33417032392d55222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73652c22657874726144617461223a22636c69656e74446174614a534f4e206d617920626520657874656e6465642077697468206164646974696f6e616c206669656c647320696e20746865206675747572652c207375636820617320746869733a205539685458764b453255526b4d6e625f307859485667227d",
    attestation: "a363666d74667061636b65646761747453746d74a263616c672663736967584630440220067a20754ab925005dbf378097c92120031581c73228d1fb4f5b881bcd7da98302207fc7b147558c7c0eba3af18bd9d121fa3d3a26d17fe3f220272178f473b6006d68617574684461746158a4bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b55d00000000df850e09db6afbdfab51697791506cfc0020455ef34e2043a87db3d4afeb39bbcb6cc32df9347c789a865ecdca129cbef58ca5010203262001215820eb151c8176b225cc651559fecf07af450fd85802046656b34c18f6cf193843c5225820927b8aa427a2be1b8834d233a2d34f61f13bfd44119c325d5896e183fee484f2",
    sign_in_challenge: "4478a10b1352348dd160c1353b0d469b5db19eb91c27f7dfa6fed39fe26af20b",
    sign_in_client_data: "7b2274797065223a22776562617574686e2e676574222c226368616c6c656e6765223a225248696843784e534e493352594d45314f7731476d3132786e726b634a5f6666707637546e2d4a71386773222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73652c22657874726144617461223a22636c69656e74446174614a534f4e206d617920626520657874656e6465642077697468206164646974696f6e616c206669656c647320696e20746865206675747572652c207375636820617320746869733a206754623533727a36456853576f6d58477a696d433151227d",
    authenticator_data: "bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b50900000000",
    signature: "304402203310b9431903c401f1be2bdc8d23a4007682dbbddcf846994947b7f465daf84002204e94dd00047b316061b3b99772b7efd95994a83ef584b3b6b825ea3550251b66",
};
const CROSS_ORIGIN: Vector = Vector {
    challenge: "3be5aacd03537142472340ab5969f240f1d87716e20b6807ac230655fa4b3b49",
    client_data: "7b2274797065223a22776562617574686e2e637265617465222c226368616c6c656e6765223a224f2d57717a514e5463554a484930437257576e7951504859647862694332674872434d475666704c4f306b222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a747275652c22657874726144617461223a22636c69656e74446174614a534f4e206d617920626520657874656e6465642077697468206164646974696f6e616c206669656c647320696e20746865206675747572652c207375636820617320746869733a207a5a7175457444523944577170573574425754467567227d",
    attestation: "a363666d74646e6f6e656761747453746d74a068617574684461746158a4bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b54500000000883f4f6014f19c09d87aa38123be48d000206e1050c0d2ca2f07c755cb2c66a74c64fa43065c18f938354d9915db2bd5ce57a501020326200121582022200a473f90b11078851550d03b4e44a2279f8c4eca27b3153dedfe03e4e97d225820cbd0be95e746ad6f5a8191be11756e4c0420e72f65b466d39bc56b8b123a9c6e",
    sign_in_challenge: "876aa517ba83fdee65fcffdbca4c84eeae5d54f8041a1fc85c991e5bbb273137",
    sign_in_client_data: "7b2274797065223a22776562617574686e2e676574222c226368616c6c656e6765223a226832716c463771445f65356c5f505f62796b7945377135645650674547685f49584a6b655737736e4d5463222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a747275652c22657874726144617461223a22636c69656e74446174614a534f4e206d617920626520657874656e6465642077697468206164646974696f6e616c206669656c647320696e20746865206675747572652c207375636820617320746869733a2039327063545644304162792d713464746d6a36656667227d",
    authenticator_data: "bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b50500000000",
    signature: "3046022100eb12fcf23b12764c0f122e22371fab92e283879fd798f38ee1841c951b6e40e7022100c76237ff9db77b3c56f30837cda6a09acfa2e915544e609c0733b1184036d1cf",
};
const TOP_ORIGIN: Vector = Vector {
    challenge: "4e1f4c6198699e33c14f192153f49d7e0e8e3577d5ac416c5f3adc92a41f27e5",
    client_data: "7b2274797065223a22776562617574686e2e637265617465222c226368616c6c656e6765223a225468394d595a68706e6a504254786b68555f53646667364f4e58665672454673587a72636b7151664a2d55222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a747275652c22746f704f726967696e223a2268747470733a2f2f6578616d706c652e636f6d227d",
    attestation: "a363666d74646e6f6e656761747453746d74a068617574684461746158a4bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b5410000000097586fd09799a76401c200455099ef2a0020b8ad59b996047ab18e2ceb57206c362da57458793481f4a8ebf101c7ca7cc0f1a5010203262001215820a1c47c1d82da4ebe82cd72207102b380670701993bc35398ae2e5726427fe01d22582086c1080d82987028c7f54ecb1b01185de243b359294a0ed210cd47480f0adc88",
    sign_in_challenge: "d54a5c8ca4b62a8e3bb321e3b2bc73856f85a10150db2939ac195739eb1ea066",
    sign_in_client_data: "7b2274797065223a22776562617574686e2e676574222c226368616c6c656e6765223a22315570636a4b53324b6f34377379486a7372787a68572d466f51465132796b3572426c584f6573656f4759222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a747275652c22746f704f726967696e223a2268747470733a2f2f6578616d706c652e636f6d222c22657874726144617461223a22636c69656e74446174614a534f4e206d617920626520657874656e6465642077697468206164646974696f6e616c206669656c647320696e20746865206675747572652c207375636820617320746869733a205569466f4a4d56525148444146574669347678557051227d",
    authenticator_data: "bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b50500000000",
    signature: "3045022100b5a70c81780d5fcc9a4f2ae9caae99058f8accaf58b91fb59329646c28ac6ffc022012e101c165db3c8e9957f0c54dd6ca9b56bc3bd2f280bd2faa6c1d02c6e5c171",
};
const LONG_ID: Vector = Vector {
    challenge: "1113c7265ccf5e65124282fa1d7819a7a14cb8539aa4cdbec7487e5f35d8ec6c",
    client_data: "7b2274797065223a22776562617574686e2e637265617465222c226368616c6c656e6765223a22455250484a6c7a50586d5553516f4c364858675a7036464d75464f61704d322d7830682d587a5859374777222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73657d",
    attestation: "a363666d74646e6f6e656761747453746d74a0686175746844617461590483bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b549000000008f3360c2cd1b0ac14ffe0795c5d2638e03ff3a761a4e1674ad6c4305869435c0eee9c286172c229bb91b48b4ada140c0863417031305cce5b4a27a88d7fe728a5f5a627de771b4b40e77f187980c124f9fe832d7136010436a056cce716680587d23187cf1fc2c62ae86fc3e508ee9617ffc74fbc10488ec16ec5e9096328669a898709b655e549738c666c1ae6281dc3b5f733c251d3eefb76ee70a3805ca91bcc18e49c8dc7f63ebcb486ba8c3d6ab52b88ff72c6a5bb47c32f3ee8683a3ddc8abf60870448ec8a21b5bdcb183c7dead870255575a6df96eb1b6a2a1019780cba9e4887b17ff1164bbbcc10eb0d86ed75984cd3fa3419103024507dfd9ce8f92c56af7914cb0bb50b87ba82a312bb7dcd93028dbdcd6adb266979667158335171e3682d37755701edbf9d872846a291d49e57ef09da1ec637f5052ed2aa7407f7e61827468e94b461844f4c67be5fa9c6055a566f8fdfc29d4bf78a9ff275f552cc68ba543fa3962eea36fd1ea8453764577d021d0a181efc1f6100ab2e4110039e21ee16970bda7432b6134492155afc126295b3a2eccd12c66a68e340969e995e3e8c9c476e395cfc21203414110779474f1c9797406637dbe414f132519d3bf0ce4f01734ef0e1a12c3ad604ff15d766b1624db6a5a7ccbff7bc35c9908df94aba277e0af48f04ff3d16381c47e5a37ed3988a67a3b1ecaa926336b33391fff04128f869991c9fabd905b6fe3ceef5f8b630ec1c5d2636d5b1961ad5ca5004170f6f5e482792aad989b0287fe91e5c479403397152f1fa56aa79b156eb47e6c8ea3eb175c34cfb38ad8e772874639b1023d4d01395c94e55831671cc022aa6fa1e02a02c2e4abc776f6960e51f83b71a8c0f207b6a347573977812c9aa5480b0011aa739bd4b76c18c000cc4757cceccb920f007c40c00e37e5ab21476cd9f6054a8fffb55a108f5c706e2cea2049d81fd321ff47d2a5761b0800955ab1d4f4889f55a84e2601c684f17a4ade7453ea49591d0b59c8d9a765052f62219cf6ef4a5dd9539f0617d6ebbebce7c000455475d18449e25c49ef9a1e3efe18c09082ebe2058d7c347defaa92f0664553b805c7d76bbfce5f330aca220ac90a789380fc479ea0d8793205813cca590a912f699ad52f991a1bc0a503c3ec4b2a696719e3c26591a87127f7305cc7e72f4c8e39355ebb06a5b1042990f38710ee7aa612ee4374bb82e878585a70a96c2a6b47f101a4ff154be4fd76a3167577a5cc54d9167c154c69ac35485e44cc898b719e1be3cc9c0fb5624b8f8a0dae10947a41bf848b6c1bb33d1006ec077d7e286e3f2a7b4843716390119449fe2721e81a5ed2333d331c7120765da58fadae73c19d9a8c4509cf8ac1e9d98b799a5274509069739b5823f3fb496663820033426988eefca53e580e0f9e0dfe0992fc2e53a97e053639f98577058f995bdbd41cefdba50102032620012158203b8176b7504489cc593046d7988abb7905a742de6ac2cdc748a873c663e90cb12258201436d5edc9a75f23999eef9d5950a5c2455514ee1014084720f841a06b828a11",
    sign_in_challenge: "ef1deba56dce48f674a447ccf63b9599258ce87648e5c396f2ef0ca1da460e3b",
    sign_in_client_data: "7b2274797065223a22776562617574686e2e676574222c226368616c6c656e6765223a22377833727057334f53505a307045664d396a75566d53574d36485a4935634f573875384d6f647047446a73222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73657d",
    authenticator_data: "bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b50d00000000",
    signature: "304502203ecef83fb12a0cae7841055f9f87103a99fd14b424194bbf06c4623d3ee6e3fd022100d2ace346db262b1374a6b70faa51f518a42ddca13a4125ce6f5052a75bac9fb6",
};
const RS256_WITH_CERTIFICATE: Vector = Vector {
    challenge: "bea8f0770009bd57f2c0df6fea9f743a27e4b61bbe923c862c7aad7a9fc8e4a6",
    client_data: "7b2274797065223a22776562617574686e2e637265617465222c226368616c6c656e6765223a2276716a776477414a76566679774e3976367039304f69666b7468752d6b6a79474c48717465705f49354b59222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73657d",
    attestation: "a363666d74667061636b65646761747453746d74a363616c672663736967584730450221008b8c5c6ea8c142c032e0be69e1353d44461c5c9109941cdda951b976eb95b6b302204d52f406c19e254b3ff9589bd18070fb055ac8db12fdd0a6734bea9d7168e900637835638159022630820222308201c7a00302010202101f6fb7a5ece81b45896b983a995da5f3300a06082a8648ce3d0403023062311e301c06035504030c15576562417574686e207465737420766563746f7273310c300a060355040a0c0357334331253023060355040b0c1c41757468656e74696361746f72204174746573746174696f6e204341310b30090603550406130241413020170d3234303130313030303030305a180f33303234303130313030303030305a305f311e301c06035504030c15576562417574686e207465737420766563746f7273310c300a060355040a0c0357334331223020060355040b0c1941757468656e74696361746f72204174746573746174696f6e310b30090603550406130241413059301306072a8648ce3d020106082a8648ce3d03010703420004b7b36b7542a11120b443c794d0c99fdc25a06b76586413d81e086163ef6fe147a557afc34e2861d9057d6d465d4705a0310550bdeeb5f35ee35b9425ab859981a360305e300c0603551d130101ff04023000300e0603551d0f0101ff040403020780301d0603551d0e04160414fb37b647bccfb9e54d989eaaacc1633868703fb3301f0603551d2304183016801445aff715b0dd786741fee996ebc16547a3931b1e300a06082a8648ce3d0403020349003046022100b86bc129d92afca7d9869a39f70f139a305b4073a39eb654d81424bed5757d91022100cf9f7c60cab7c4a7d3e7f0020f281a93d4fd0a9f95121b989f56932a68885fba68617574684461746159021bbfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b55d00000000428f8878298b9862a36ad8c7527bfef20020992a18acc83f67533600c1138a4b4c4bd236de13629cf025ed17cb00b00b74dfa4010303390100205901b403fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000012143010001",
    sign_in_challenge: "295f59f5fa8fe62c5aca9e27626c78c8da376ae6d8cd2dd29aebad601e1bc4c5",
    sign_in_client_data: "7b2274797065223a22776562617574686e2e676574222c226368616c6c656e6765223a224b56395a39667150356978617970346e596d7834794e6f33617562597a5333536d75757459423462784d55222c226f726967696e223a2268747470733a2f2f6578616d706c652e6f7267222c2263726f73734f726967696e223a66616c73657d",
    authenticator_data: "bfabc37432958b063360d3ad6461c9c4735ae7f8edd46592a5e0f01452b2e4b51900000000",
    signature: "01063d52d7c39b4d432fc7063c5d93e582bdcb16889cd71f888d67d880ea730a428498d3bc8e1ee11f2b1ecbe6c292b118c55ffaaddefa8cad0a54dd137c51f1eec673f1bb6c4d1789d6826a222b22d0f585fc901fdc933212e579d199b89d672aa44891333e6a1355536025e82b25590256c3538229b55737083b2f6b9377e49e2472f11952f79fdd0da180b5ffd901b4049a8f081bb40711bef76c62aed943571f2d0575304cb549d68d8892f95086a30f93716aee818f8dc06e96c0d5e0ed4cfa9fd8773d90464b68cf140f7986666ff9c9e3302acd0535d60d769f465e2ab57ef8aabc89fccfef7ba32a64154a8b3d26be2298f470b8cc5377dbe3dfd4b0b45f8f01e63bde6cfc76b62771f9b70aa27cf40152cad93aa5acd784fd4b90f676e2ea828d0bf2400aebbaae4153e5838f537f88b6228346782a93a899be66ec77de45b3efcf311da6321c92e6b0cd11bfe653bf3e98cee8e341f02d67dbb6f9c98d9e8178090cfb5b70fbc6d541599ac794ae2f1d4de1286ec8de8c2daf7b1d15c8438e90d924df5c19045220a4c8438c1b979bbe016cf3d0eeec23c3999d4882cc645b776de930756612cdc6dd398160ff02a6",
};

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

const ORIGINS: &[&str] = &["https://example.org"];

/// The vectors do not all have user verification.
fn unverified(challenge: &[u8]) -> Expected<'_> {
    Expected { user_verification: false, ..Expected::new(challenge, ORIGINS, "example.org") }
}

impl Vector {
    fn register(&self, framed_by: &[&str]) -> Result<Credential, Refused> {
        let challenge = hex(self.challenge);
        register(&hex(self.client_data), &hex(self.attestation), &Expected { framed_by, ..unverified(&challenge) })
    }

    fn sign_in(&self, credential: &Credential, framed_by: &[&str]) -> Result<SignedIn, Refused> {
        let challenge = hex(self.sign_in_challenge);
        let expected = Expected { framed_by, ..unverified(&challenge) };
        sign_in(credential, &hex(self.sign_in_client_data), &hex(self.authenticator_data), &hex(self.signature), &expected)
    }
}

#[test]
fn the_vectors_of_the_specification_register_and_sign_in() {
    for vector in [NONE, PACKED_SELF, LONG_ID] {
        let credential = vector.register(&[]).unwrap();
        assert_eq!(vector.sign_in(&credential, &[]).map(|s| (s.sign_count, s.counter_stuck)), Ok((0, false)));
    }
    let credential = NONE.register(&[]).unwrap();
    assert_eq!(credential.id, hex("f91f391db4c9b2fde0ea70189cba3fb63f579ba6122b33ad94ff3ec330084be4"));
    assert_eq!(credential.aaguid.to_vec(), hex("8446ccb9ab1db374750b2367ff6f3a1f"));
    assert!(credential.backup_eligible && credential.backed_up && !credential.user_verified);
    assert_eq!(LONG_ID.register(&[]).unwrap().id.len(), MAX_CREDENTIAL_ID);
}

#[test]
fn the_vector_of_a_framed_page_needs_the_name_of_the_other_site() {
    assert_eq!(TOP_ORIGIN.register(&[]), Err(Refused::Framed));
    assert_eq!(TOP_ORIGIN.register(&["https://example.net"]), Err(Refused::Framed));
    let framed_by = &["https://example.com"];
    let credential = TOP_ORIGIN.register(framed_by).unwrap();
    assert!(TOP_ORIGIN.sign_in(&credential, framed_by).is_ok());
    assert_eq!(TOP_ORIGIN.sign_in(&credential, &[]), Err(Refused::Framed));
    // Framed, and the browser does not say by whom.
    assert_eq!(CROSS_ORIGIN.register(framed_by), Err(Refused::Framed));
}

#[test]
fn the_rs256_vector_signs_in_and_its_certificate_is_not_taken() {
    assert_eq!(RS256_WITH_CERTIFICATE.register(&[]), Err(Refused::Attestation));
    let object = hex(RS256_WITH_CERTIFICATE.attestation);
    let data = cbor::whole(&object).unwrap().text_key("authData").and_then(Item::as_bytes).unwrap();
    let challenge = hex(RS256_WITH_CERTIFICATE.challenge);
    let credential = register(&hex(RS256_WITH_CERTIFICATE.client_data), &unattested(data), &unverified(&challenge)).unwrap();
    assert!(RS256_WITH_CERTIFICATE.sign_in(&credential, &[]).is_ok());
    let mut other = hex(RS256_WITH_CERTIFICATE.signature);
    other[100] ^= 1;
    let signed = sign_in(
        &credential,
        &hex(RS256_WITH_CERTIFICATE.sign_in_client_data),
        &hex(RS256_WITH_CERTIFICATE.authenticator_data),
        &other,
        &unverified(&hex(RS256_WITH_CERTIFICATE.sign_in_challenge)),
    );
    assert_eq!(signed, Err(Refused::BadSignature));
}

// ---- a device of our own ----

const CHALLENGE: &[u8] = b"sixteen bytes ok";
const UP: u8 = FLAG_USER_PRESENT;
const UV: u8 = FLAG_USER_VERIFIED;
const BE: u8 = FLAG_BACKUP_ELIGIBLE;
const BS: u8 = FLAG_BACKED_UP;
const AT: u8 = FLAG_ATTESTED;
const ED: u8 = FLAG_EXTENSIONS;

fn expected() -> Expected<'static> {
    Expected::new(CHALLENGE, ORIGINS, "example.org")
}

fn device() -> p256::SigningKey {
    p256::SigningKey::from_bytes(&[7; 32]).unwrap()
}

/// `bytes` as CBOR, with the shortest head for its length.
fn byte_string(bytes: &[u8]) -> Vec<u8> {
    let head = match bytes.len() {
        len @ 0..=23 => vec![0x40 + len as u8],
        len @ 24..=255 => vec![0x58, len as u8],
        len => [&[0x59][..], &(len as u16).to_be_bytes()].concat(),
    };
    [&head, bytes].concat()
}

fn text(word: &str) -> Vec<u8> {
    [&[0x60 + word.len() as u8], word.as_bytes()].concat()
}

/// {1: 2, 3: -7, -1: 1, -2: x, -3: y}
fn cose() -> Vec<u8> {
    let point = device().public_key();
    [&[0xa5, 1, 2, 3, 0x26, 0x20, 1, 0x21, 0x58, 32], &point[1..33], &[0x22, 0x58, 32], &point[33..]].concat()
}

fn attested(id: &[u8], key: &[u8]) -> Vec<u8> {
    [&[9; 16][..], &(id.len() as u16).to_be_bytes(), id, key].concat()
}

fn data(flags: u8, count: u32, rest: &[u8]) -> Vec<u8> {
    [&sha256(b"example.org")[..], &[flags], &count.to_be_bytes(), rest].concat()
}

fn attestation(format: &str, statement: &[u8], data: &[u8]) -> Vec<u8> {
    [&[0xa3], &text("fmt")[..], &text(format), &text("attStmt"), statement, &text("authData"), &byte_string(data)].concat()
}

fn unattested(data: &[u8]) -> Vec<u8> {
    attestation("none", &[0xa0], data)
}

fn client(ceremony: &str) -> String {
    let challenge = base64url::encode(CHALLENGE);
    format!(r#"{{"type":"webauthn.{ceremony}","challenge":"{challenge}","origin":"https://example.org","crossOrigin":false}}"#)
}

fn register_data(data: &[u8]) -> Result<Credential, Refused> {
    register(client("create").as_bytes(), &unattested(data), &expected())
}

fn register_key(key: &[u8]) -> Result<Credential, Refused> {
    register_data(&data(UP | UV | AT, 0, &attested(b"id", key)))
}

fn credential() -> Credential {
    register_key(&cose()).unwrap()
}

/// A sign-in that the device signed, whatever is in it.
fn answer(credential: &Credential, client: &str, data: &[u8], expected: &Expected) -> Result<SignedIn, Refused> {
    let signature = device().sign(&signed_bytes(data, client.as_bytes())).to_der();
    sign_in(credential, client.as_bytes(), data, &signature, expected)
}

fn answer_client(client: &str) -> Result<SignedIn, Refused> {
    answer(&credential(), client, &data(UP | UV, 0, &[]), &expected())
}

fn answer_data(data: &[u8]) -> Result<SignedIn, Refused> {
    answer(&credential(), &client("get"), data, &expected())
}

#[test]
fn a_registration_gives_what_to_store() {
    let stored = register_data(&data(UP | UV | BE | AT, 5, &attested(b"the id", &cose()))).unwrap();
    let wanted = Credential {
        id: b"the id".to_vec(),
        public_key: cose(),
        sign_count: 5,
        user_verified: true,
        backup_eligible: true,
        backed_up: false,
        aaguid: [9; 16],
    };
    assert_eq!(stored, wanted);
}

#[test]
fn an_answer_to_the_other_ceremony_is_refused() {
    assert!(answer_client(&client("get")).is_ok());
    assert_eq!(answer_client(&client("create")), Err(Refused::Ceremony));
    let object = unattested(&data(UP | UV | AT, 0, &attested(b"id", &cose())));
    assert_eq!(register(client("get").as_bytes(), &object, &expected()), Err(Refused::Ceremony));
}

#[test]
fn another_or_a_short_challenge_is_refused() {
    let check = |challenge: &[u8]| {
        let client = client("get").replace(&base64url::encode(CHALLENGE), &base64url::encode(challenge));
        let signed = answer(&credential(), &client, &data(UP | UV, 0, &[]), &Expected { challenge, ..expected() });
        (answer_client(&client), signed)
    };
    assert_eq!(check(b"sixteen bytes no"), (Err(Refused::Challenge), check(CHALLENGE).0));
    // It matches, and is too easy to guess.
    assert_eq!(check(&CHALLENGE[..15]).1, Err(Refused::Challenge));
    assert_eq!(check(b"").1, Err(Refused::Challenge));
}

#[test]
fn only_an_exact_origin_is_taken() {
    let from = |origin: &str| answer_client(&client("get").replace("https://example.org", origin));
    assert!(from("https://example.org").is_ok());
    for origin in ["http://example.org", "https://example.org/", "https://example.org.evil.test", "https://a.example.org", "https://example.org:444", "https://EXAMPLE.org", "", "null"] {
        assert_eq!(from(origin), Err(Refused::Origin), "{origin}");
    }
    let two = Expected { origins: &["https://example.org", "https://www.example.org"], ..expected() };
    let client = client("get").replace("https://example.org", "https://www.example.org");
    assert!(answer(&credential(), &client, &data(UP | UV, 0, &[]), &two).is_ok());
}

#[test]
fn a_frame_is_refused_unless_its_site_is_listed() {
    let framed = |members: &str| client("get").replace(r#""crossOrigin":false"#, members);
    let named = framed(r#""crossOrigin":true,"topOrigin":"https://other.test""#);
    assert_eq!(answer_client(&named), Err(Refused::Framed));
    let allow = Expected { framed_by: &["https://other.test"], ..expected() };
    let check = |client: &str| answer(&credential(), client, &data(UP | UV, 0, &[]), &allow);
    assert!(check(&named).is_ok());
    assert_eq!(check(&framed(r#""crossOrigin":true"#)), Err(Refused::Framed));
    // Not a frame, though frames are allowed. An older browser says nothing.
    assert!(check(&client("get")).is_ok());
    assert!(answer_client(&client("get").replace(r#","crossOrigin":false"#, "")).is_ok());
    // A site above it without the flag is still one above it.
    assert_eq!(answer_client(&framed(r#""topOrigin":"https://other.test""#)), Err(Refused::Framed));
    assert_eq!(answer_client(&framed(r#""crossOrigin":"true""#)), Err(Refused::Malformed));
}

#[test]
fn client_data_that_is_not_the_browsers_json_is_refused() {
    let good = client("get");
    assert!(answer_client(&format!("\u{feff}{good}")).is_ok(), "one byte order mark is stripped");
    for bad in ["", "[]", "{}", &good[..good.len() - 1], &format!("{good} x"), &good.replace("origin", "0rigin"), &good.replace("type", "typo")] {
        assert_eq!(answer_client(bad), Err(Refused::Malformed), "{bad}");
    }
    let twice = good.replace(r#"{"type""#, r#"{"origin":"https://example.org","type""#);
    assert_eq!(answer_client(&twice), Err(Refused::Malformed), "two origins");
    let padded = |len: usize| good.clone() + &" ".repeat(len - good.len());
    assert!(answer_client(&padded(MAX_CLIENT_DATA)).is_ok());
    assert_eq!(answer_client(&padded(MAX_CLIENT_DATA + 1)), Err(Refused::Malformed));
    assert_eq!(sign_in(&credential(), &[0xff], &data(UP | UV, 0, &[]), &[], &expected()), Err(Refused::Malformed));
}

#[test]
fn a_credential_of_another_site_is_refused() {
    let mut other = data(UP | UV, 0, &[]);
    other[31] ^= 1;
    assert_eq!(answer_data(&other), Err(Refused::RelyingParty));
}

#[test]
fn the_person_has_to_be_there_and_verified() {
    assert_eq!(answer_data(&data(UV, 0, &[])), Err(Refused::UserNotPresent));
    assert_eq!(answer_data(&data(UP, 0, &[])), Err(Refused::UserNotVerified));
    let lax = Expected { user_verification: false, ..expected() };
    let signed = answer(&credential(), &client("get"), &data(UP, 0, &[]), &lax).unwrap();
    assert!(!signed.user_verified);
    assert_eq!(register_data(&data(UP | AT, 0, &attested(b"id", &cose()))), Err(Refused::UserNotVerified));
}

#[test]
fn backup_flags_that_contradict_are_refused() {
    assert_eq!(answer_data(&data(UP | UV | BS, 0, &[])), Err(Refused::Backup));
    assert_eq!(answer_data(&data(UP | UV | BE, 0, &[])), Err(Refused::Backup), "the stored one may not be copied");
    let synced = Credential { backup_eligible: true, ..credential() };
    let check = |flags| answer(&synced, &client("get"), &data(flags, 0, &[]), &expected());
    assert_eq!(check(UP | UV), Err(Refused::Backup));
    assert_eq!(check(UP | UV | BE).map(|s| s.backed_up), Ok(false));
    assert_eq!(check(UP | UV | BE | BS).map(|s| s.backed_up), Ok(true));
}

#[test]
fn a_counter_that_does_not_go_up_is_told() {
    let stuck = |stored, sent| {
        let stored = Credential { sign_count: stored, ..credential() };
        let signed = answer(&stored, &client("get"), &data(UP | UV, sent, &[]), &expected()).unwrap();
        assert_eq!(signed.sign_count, sent);
        signed.counter_stuck
    };
    assert!(!stuck(0, 0), "no counter");
    assert!(!stuck(0, 1));
    assert!(!stuck(0x0102_0304, 0x0102_0305));
    assert!(stuck(7, 7));
    assert!(stuck(7, 6));
    assert!(stuck(7, 0));
}

#[test]
fn authenticator_data_of_another_layout_is_refused() {
    let key = attested(b"id", &cose());
    assert!(answer_data(&data(UP | UV | ED, 0, &[0xa1, 0x61, b'a', 0xf5])).is_ok());
    assert!(register_data(&data(UP | UV | AT | ED, 0, &[&key[..], &[0xa0]].concat())).is_ok());
    for (flags, rest) in [(0, &[0][..]), (ED, &[]), (ED, &[0xa0, 0]), (ED, &[0x01]), (AT, &key)] {
        assert_eq!(answer_data(&data(UP | UV | flags, 0, rest)), Err(Refused::Malformed), "{flags} {rest:?}");
    }
    assert_eq!(answer_data(&data(UP | UV, 0, &[])[..36]), Err(Refused::Malformed));
    assert_eq!(register_data(&data(UP | UV, 0, &[])), Err(Refused::Malformed), "no key");
    assert_eq!(register_data(&data(UP | UV | AT, 0, &[&key[..], &[0]].concat())), Err(Refused::Malformed));
    let registered = data(UP | UV | AT, 0, &key);
    for end in 0..registered.len() {
        assert_eq!(register_data(&registered[..end]), Err(Refused::Malformed), "{end}");
    }
}

#[test]
fn a_credential_id_is_1_to_1023_bytes() {
    let with = |len: usize| register_data(&data(UP | UV | AT, 0, &attested(&vec![1; len], &cose()))).map(|c| c.id.len());
    assert_eq!(with(1), Ok(1));
    assert_eq!(with(1023), Ok(1023));
    assert_eq!(with(0), Err(Refused::Malformed));
    assert_eq!(with(1024), Err(Refused::Malformed));
}

#[test]
fn input_that_is_too_long_is_refused() {
    // An extension that fills the data up to a length.
    let filled = |len: usize| data(UP | UV | ED, 0, &[&[0xa1, 0x61, b'a'], &byte_string(&vec![0; len - 37 - 6])[..]].concat());
    assert!(answer_data(&filled(MAX_AUTHENTICATOR_DATA)).is_ok());
    assert_eq!(answer_data(&filled(MAX_AUTHENTICATOR_DATA + 1)), Err(Refused::Malformed));
    // The object around it, with a member that nobody asked for.
    let object = |extra: usize| {
        let inner = data(UP | UV | AT, 0, &attested(b"id", &cose()));
        let mut object = [&unattested(&inner)[..], &text("more"), &byte_string(&vec![0; extra])].concat();
        object[0] = 0xa4;
        object
    };
    let room = MAX_AUTHENTICATOR_DATA - object(256).len() + 256;
    let check = |object: &[u8]| register(client("create").as_bytes(), object, &expected());
    assert!(check(&object(room)).is_ok());
    assert_eq!(check(&object(room + 1)), Err(Refused::Malformed));
}

#[test]
fn only_a_good_es256_or_rs256_key_is_taken() {
    assert!(register_key(&cose()).is_ok());
    let changed = |at: usize, value: u8| {
        let mut key = cose();
        key[at] = value;
        register_key(&key)
    };
    assert_eq!(changed(2, 1), Err(Refused::Key), "kty");
    assert_eq!(changed(4, 0x27), Err(Refused::Key), "EdDSA");
    assert_eq!(changed(6, 2), Err(Refused::Key), "another curve");
    assert_eq!(changed(20, cose()[20] ^ 1), Err(Refused::Key), "not on the curve");
    let point = device().public_key();
    // The point is the same 65 bytes, cut in another place.
    let shifted = [&[0xa5, 1, 2, 3, 0x26, 0x20, 1, 0x21, 0x58, 31], &point[1..32], &[0x22, 0x58, 33], &point[32..]].concat();
    assert_eq!(register_key(&shifted), Err(Refused::Key));
    let compressed = [&[0xa5, 1, 2, 3, 0x26, 0x20, 1, 0x21, 0x58, 32], &point[1..33], &[0x22, 0xf5]].concat();
    assert_eq!(register_key(&compressed), Err(Refused::Key));
    // {1: 3, 3: -257, -1: n, -2: e}, with an n of 1024, 2048 and 4104 bits.
    let rsa = |n: &[u8]| register_key(&[&[0xa4, 1, 3, 3, 0x39, 1, 0, 0x20], &byte_string(n)[..], &[0x21, 0x43, 1, 0, 1]].concat());
    assert_eq!(rsa(&[0xff; 128]), Err(Refused::Key));
    assert!(rsa(&[0xff; 256]).is_ok());
    assert_eq!(rsa(&[&[0xff; 512][..], &[0xff]].concat()), Err(Refused::Key));
}

#[test]
fn self_attestation_is_signed_by_the_new_key() {
    let inner = data(UP | UV | AT, 0, &attested(b"id", &cose()));
    let client = client("create");
    let good = device().sign(&signed_bytes(&inner, client.as_bytes())).to_der();
    let other = device().sign(b"something else").to_der();
    let check = |alg: u8, sig: &[u8], x5c: bool| {
        let mut statement = [&[0xa2], &text("alg")[..], &[alg], &text("sig"), &byte_string(sig)].concat();
        if x5c {
            statement[0] = 0xa3;
            statement.extend([&text("x5c")[..], &[0x80]].concat());
        }
        register(client.as_bytes(), &attestation("packed", &statement, &inner), &expected())
    };
    assert!(check(0x26, &good, false).is_ok());
    assert_eq!(check(0x26, &other, false), Err(Refused::Attestation));
    assert_eq!(check(0x27, &good, false), Err(Refused::Attestation), "another algorithm");
    assert_eq!(check(0x26, &good, true), Err(Refused::Attestation), "a certificate");
}

#[test]
fn other_attestations_are_refused() {
    let inner = data(UP | UV | AT, 0, &attested(b"id", &cose()));
    let check = |format: &str, statement: &[u8]| register(client("create").as_bytes(), &attestation(format, statement, &inner), &expected());
    assert!(check("none", &[0xa0]).is_ok());
    assert_eq!(check("none", &[0xa1, 0x61, b'a', 0]), Err(Refused::Attestation), "a statement where there is none");
    assert_eq!(check("none", &[0x80]), Err(Refused::Attestation));
    assert_eq!(check("packed", &[0xa0]), Err(Refused::Attestation));
    assert_eq!(check("fido-u2f", &[0xa0]), Err(Refused::Attestation));
}

#[test]
fn only_the_stored_key_over_this_answer_is_a_good_signature() {
    let (client, data) = (client("get"), data(UP | UV, 1, &[]));
    let check = |credential: &Credential, signature: &[u8]| sign_in(credential, client.as_bytes(), &data, signature, &expected());
    let signature = device().sign(&signed_bytes(&data, client.as_bytes()));
    assert!(check(&credential(), &signature.to_der()).is_ok());
    assert_eq!(check(&credential(), &signature.to_bytes()), Err(Refused::BadSignature), "not DER");
    assert_eq!(check(&credential(), &[]), Err(Refused::BadSignature));
    // The parts signed alone, or in the other order.
    let hash = sha256(client.as_bytes());
    for message in [&data[..], &hash, &[&hash[..], &data].concat()] {
        assert_eq!(check(&credential(), &device().sign(message).to_der()), Err(Refused::BadSignature));
    }
    let other = NONE.register(&[]).unwrap();
    let other = Credential { backup_eligible: false, ..other };
    assert_eq!(check(&other, &signature.to_der()), Err(Refused::BadSignature));
    let broken = Credential { public_key: vec![0xa0], ..credential() };
    assert_eq!(check(&broken, &signature.to_der()), Err(Refused::Key));
}
